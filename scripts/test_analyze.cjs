// Run with node --test scripts/test_analyze.cjs. No Tauri runtime required.
const { test } = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const vm = require("node:vm");
const path = require("node:path");
const app = fs.readFileSync(path.join(__dirname, "../dist/app.js"), "utf8");
const code = app.split("/* ================= analyze ================= */")[1]
  .split("/* ================= status ================= */")[0];

function setup(load, rescan) {
  const nodes = {};
  function element(html = "") {
    return {
      html, children: [],
      set innerHTML(value) { this.html = value; this.children = []; },
      appendChild(el) { this.children.push(el); },
    };
  }
  const ctx = vm.createContext({
    window: {}, h: element, $: id => nodes[id] ??= element(),
    inv: cmd => cmd === "mole_root" ? "/cli" : rescan(),
    runJson: load, esc: String, sh: String, fmtBytes: n => n + "B", t: k => k,
  });
  vm.runInContext(code + '\nanStack = ["/"];', ctx);
  return {
    load: ctx.anLoad, rescan: nodes["#an-rescan"].onclick,
    list: () => nodes["#an-list"].children.map(el => el.html).join(""),
  };
}

test("partial and unknown sizes remain distinguishable from empty folders", async () => {
  const ui = setup(() => JSON.stringify({ entries: [
    { name: "unknown", size: 0, scan_status: "unavailable" },
    { name: "empty", size: 0 },
    { name: "partial", size: 0, scan_status: "partial" },
  ] }));
  await ui.load();
  assert.match(ui.list(), /an.incomplete/);
  assert.match(ui.list(), /an.partial/);
  assert.match(ui.list(), /—/);
  assert.match(ui.list(), /0B/);
  assert.doesNotMatch(ui.list(), /NaN/);
});

test("a late CLI response cannot overwrite a rescan", async () => {
  let resolve;
  const slow = new Promise(r => { resolve = r; });
  const ui = setup(() => slow, () => [{ name: "fresh", size: 128, shared: 32, skipped: 1 }]);
  const old = ui.load();
  await ui.rescan();
  resolve(JSON.stringify({ entries: [{ name: "old", size: 42 }] }));
  await old;
  assert.match(ui.list(), /fresh/);
  assert.match(ui.list(), /an.shared/);
  assert.match(ui.list(), /an.skipped/);
  assert.doesNotMatch(ui.list(), /old/);
});
