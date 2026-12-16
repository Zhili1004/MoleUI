// Read metadata only. Each visible row is an independent directory total.
use serde::Serialize;
use std::collections::HashSet;
use std::ffi::CString;
use std::fs;
use std::os::unix::{ffi::OsStrExt, fs::MetadataExt};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Serialize, Debug)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub is_dir: bool,
    pub scan_status: &'static str,
    pub skipped: usize,
    pub shared: u64,
}

// Darwin packs attributes in bitmap order on 4-byte boundaries. Request
// fixed slots even for unsupported attributes, then check the returned masks.
#[repr(C, packed(4))]
#[derive(Default)]
struct Allocation {
    len: u32,
    returned: [u32; 5],
    inode: u64,
    links: u32,
    total: u64,
    data: u64,
    volume: u32,
    stream: u64,
}

fn allocation(path: &Path) -> Option<Allocation> {
    use libc::*;
    let name = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut attrs = attrlist {
        bitmapcount: ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_FILEID,
        volattr: 0,
        dirattr: 0,
        fileattr: ATTR_FILE_LINKCOUNT | ATTR_FILE_ALLOCSIZE | ATTR_FILE_DATAALLOCSIZE,
        forkattr: ATTR_CMNEXT_REALDEVID | ATTR_CMNEXT_CLONEID,
    };
    let mut a = Allocation::default();
    let len = std::mem::size_of::<Allocation>();
    // SAFETY: both buffers live for the call. The output is a zeroed,
    // fixed-size integer record and the kernel receives its exact capacity.
    let rc = unsafe {
        getattrlist(
            name.as_ptr(),
            (&raw mut attrs).cast(),
            (&raw mut a).cast(),
            len,
            FSOPT_NOFOLLOW | FSOPT_PACK_INVAL_ATTRS | FSOPT_ATTR_CMN_EXTENDED,
        )
    };
    (rc == 0
        && a.len as usize == len
        && a.returned[0] & ATTR_CMN_FILEID != 0
        && a.returned[3] & attrs.fileattr == attrs.fileattr
        && a.returned[4] & attrs.forkattr == attrs.forkattr)
        .then_some(a)
}

#[derive(Default)]
struct Usage {
    links: HashSet<(u32, u64)>,
    streams: HashSet<(u32, u64)>,
    size: u64,
    shared: u64,
    skipped: usize,
}

impl Usage {
    fn add(&mut self, file: Allocation) {
        if file.links > 1 && !self.links.insert((file.volume, file.inode)) {
            self.shared += file.total;
        } else if file.data > 0
            && file.stream != 0
            && !self.streams.insert((file.volume, file.stream))
        {
            // Identical APFS data streams can still have different resource forks.
            let duplicate = file.total.min(file.data);
            self.shared += duplicate;
            self.size += file.total - duplicate;
        } else {
            self.size += file.total;
        }
    }

    fn visit(&mut self, path: &Path, device: u64, home: &Path, regular: bool) {
        if regular {
            if let Some(file) = allocation(path) {
                self.add(file);
                return;
            }
        }
        let Ok(meta) = fs::symlink_metadata(path) else {
            self.skipped += 1;
            return;
        };
        if meta.dev() != device {
            self.skipped += 1;
            return;
        }
        if !meta.is_dir() {
            // Filesystems without clone IDs still get hard-link accounting.
            self.add(Allocation {
                volume: meta.dev() as u32,
                inode: meta.ino(),
                links: meta.nlink() as u32,
                total: meta.blocks() * 512,
                ..Default::default()
            });
            return;
        }
        if deferred(path, home) {
            self.skipped += 1;
            return;
        }
        self.size += meta.blocks() * 512;
        let Ok(children) = fs::read_dir(path) else {
            self.skipped += 1;
            return;
        };
        for child in children {
            match child {
                Ok(item) => self.visit(
                    &item.path(),
                    device,
                    home,
                    item.file_type().is_ok_and(|t| t.is_file()),
                ),
                Err(_) => self.skipped += 1,
            }
        }
    }
}

fn deferred(path: &Path, home: &Path) -> bool {
    let local = path.strip_prefix("/System/Volumes/Data").unwrap_or(path);
    matches!(
        local.to_str(),
        Some("/Volumes" | "Volumes" | "/System/Volumes" | "/dev")
    ) || path
        .strip_prefix(home)
        .or_else(|_| local.strip_prefix(home.strip_prefix("/").unwrap_or(home)))
        .is_ok_and(|p| {
            p.starts_with("Library/CloudStorage") || p.starts_with("Library/Mobile Documents")
        })
}

pub fn scan(root: &Path) -> Result<Vec<Entry>, String> {
    if !root.is_absolute()
        || !fs::symlink_metadata(root)
            .map_err(|e| e.to_string())?
            .is_dir()
    {
        return Err("Expected an absolute directory path".into());
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let items = fs::read_dir(root)
        .and_then(|it| it.collect::<Result<Vec<_>, _>>())
        .map_err(|e| e.to_string())?;
    let jobs = Mutex::new(items.into_iter());
    let rows = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| loop {
                let Some(item) = jobs.lock().unwrap().next() else {
                    break;
                };
                let path = item.path();
                let mut usage = Usage::default();
                let mut status = "complete";
                let is_dir = item.file_type().is_ok_and(|t| t.is_dir());
                if is_dir && deferred(&path, &home) {
                    status = "deferred";
                } else if let Ok(meta) = fs::symlink_metadata(&path) {
                    usage.visit(&path, meta.dev(), &home, meta.is_file());
                    if usage.skipped != 0 {
                        status = if usage.size == 0 {
                            "unavailable"
                        } else {
                            "partial"
                        };
                    }
                } else {
                    status = "unavailable";
                }
                rows.lock().unwrap().push(Entry {
                    name: item.file_name().to_string_lossy().into_owned(),
                    path,
                    is_dir,
                    size: usage.size,
                    scan_status: status,
                    skipped: usage.skipped,
                    shared: usage.shared,
                });
            });
        }
    });
    let mut entries = rows.into_inner().unwrap();
    entries.sort_by(|a, b| b.size.cmp(&a.size).then(a.name.cmp(&b.name)));
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn identical_streams_share_data_only_on_the_same_volume() {
        let mut usage = Usage::default();
        for (volume, inode) in [(1, 2), (1, 2), (1, 3), (2, 3)] {
            usage.add(Allocation {
                volume,
                inode,
                links: 2,
                stream: 42,
                data: 4096,
                total: 8192,
                ..Default::default()
            });
        }
        assert_eq!(usage.size, 8192 + 4096 + 8192);
        assert_eq!(usage.shared, 8192 + 4096);
    }

    #[test]
    fn guard_cloud_and_mounted_volumes() {
        let home = Path::new("/Users/test");
        for path in [
            "/Volumes",
            "/System/Volumes",
            "/System/Volumes/Data/Volumes",
            "/Users/test/Library/CloudStorage",
            "/System/Volumes/Data/Users/test/Library/Mobile Documents/Docs",
        ] {
            assert!(deferred(Path::new(path), home), "{path}");
        }
        assert!(!deferred(Path::new("/Volumes/Local"), home));
        assert!(!deferred(
            Path::new("/Users/test/Library/CloudStorage-old"),
            home
        ));
    }

    #[test]
    fn allocated_blocks_hardlinks_clones_and_symlinks() {
        let root = std::env::temp_dir().join(format!("disk-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let dir = root.join("group");
        fs::create_dir(&dir).unwrap();
        let file = dir.join("original");
        fs::write(&file, vec![27u8; 32768]).unwrap();
        let bytes = fs::metadata(&file).unwrap().blocks() * 512;
        let link = dir.join("cycle");
        symlink(&root, &link).unwrap();
        fs::hard_link(&file, dir.join("link")).unwrap();
        let copy = dir.join("copy");
        let src = CString::new(file.as_os_str().as_bytes()).unwrap();
        let dst = CString::new(copy.as_os_str().as_bytes()).unwrap();
        // SAFETY: both paths are valid NUL-terminated strings in the test directory.
        let cloned = unsafe { libc::clonefile(src.as_ptr(), dst.as_ptr(), 0) } == 0;
        let rows = scan(&root).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].scan_status, "complete");
        assert_eq!(
            rows[0].size,
            bytes
                + fs::symlink_metadata(&link).unwrap().blocks() * 512
                + fs::metadata(&dir).unwrap().blocks() * 512
        );
        assert_eq!(rows[0].shared, if cloned { bytes * 2 } else { bytes });
        assert!(scan(&link).is_err());
        fs::remove_dir_all(root).unwrap();
    }
}
