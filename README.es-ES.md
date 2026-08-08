

<p align="center">
  <img src="assets/banner.svg" alt="MoleUI" width="100%">
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-ff5e8e" alt="License: GPL-3.0"></a>
  <img src="https://img.shields.io/badge/macOS-11%2B-a06bff" alt="macOS 11+">
  <img src="https://img.shields.io/badge/arch-Intel%20%7C%20Apple%20Silicon-ff9550" alt="Universal">
  <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20Tauri-orange" alt="Rust + Tauri">
  <a href="https://buymeacoffee.com/zhili1004"><img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-%E2%98%95-ffdd00?logo=buymeacoffee&logoColor=black" alt="Buy Me a Coffee"></a>
</p>

<p align="center">
  <b>Español</b> · <a href="#中文">中文</a>
</p>

---

**MoleUI** es una interfaz gráfica nativa para macOS de [tw93/Mole](https://github.com/tw93/Mole) (más de 55,000 ⭐ en GitHub). Mole en sí es una potente herramienta de línea de comandos para limpiar Mac: elimina archivos basura, libera espacio de almacenamiento, desinstala aplicaciones y optimiza tu sistema. MoleUI lo envuelve en un elegante y fácil de usar "cascarón de vidrio líquido", convirtiendo una herramienta principalmente de CLI en una aplicación de Mac lista para usar que cualquiera puede utilizar.

> ❤️ **Un tributo al autor original [@tw93](https://github.com/tw93):** MoleUI es solo una capa gráfica; todo el poder real de limpieza proviene de Mole. Si te ha sido útil, por favor ve [a darle una estrella al proyecto original](https://github.com/tw93/Mole).

<p align="center">
  <img src="assets/dashboard.png" alt="MoleUI dashboard" width="820">
</p>

## ✨ Características

- **🖥 Universal — Intel y Apple Silicon** — un solo instalador se ejecuta de forma nativa en ambas arquitecturas de chips.
- **🦀 Ligero, escrito en Rust** — construido sobre Tauri con el WebView del sistema; el instalador tiene menos de 13 MB.
- **🔒 Privacidad primero** — ningún dato sale de tu Mac, sin demonios en segundo plano; toda la limpieza se realiza localmente y la red solo se utiliza cuando explícitamente "Buscas actualizaciones".
- **🧹 Conjunto completo de características de Mole** — limpieza profunda (cachés / registros / datos del navegador / archivos huérfanos), desinstalación de aplicaciones (incluyendouyendoendo residuos, enviados a la Papelera por defecto para que sigan siendo recuperables), optimización del sistema, purga de artefactos de proyectos (`node_modules`, `target`, …), limpieza de instaladores, análisis visual del disco, estado del sistema en tiempo real e historial de limpieza.
- **🎯 Escanear → marcar → limpiar** — al entrar en un módulo se escanea automáticamente; los resultados se agrupan por categoría con tamaños y casillas de verificación individuales, y cualquier directorio que desmarques se añade a la lista blanca. La limpieza a nivel de sistema pasa por el **diálogo de autorización nativo de macOS** (compatible con Touch ID) — nunca escribes una contraseña en la terminal.
- **🌗 Bilingüe + claro/oscuro automático** — sigue la apariencia del sistema; cambia de idioma con un solo clic en la barra lateral.
- **📦 Firmado y notariado oficialmente** — Firmado con ID de Desarrollador y notariado por Apple, por lo que se ejecuta directamente tras la descarga sin avisos de "desarrollador no identificado".
- **⌨️ Modo avanzado** — se mantiene la terminal interactiva completa de `mole` para usuarios avanzados.

## 📥 Instalación

1. Descarga la última versión `MoleUI_x.y.z_universal.dmg` desde [Releases](../../releases).
2. Abre el DMG y arrastra **MoleUI** a Aplicaciones.
3. Ábrelo — **la CLI de Mole ya está empaquetada dentro de la app, no hay que instalar nada más.**

> MoleUI viene con Mole integrado y funciona de serie. Si ya tienes `mole` instalado en tu sistema (por ejemplo, vía Homebrew), MoleUI preferirá esa copia.

## 🔨 Compilar desde el código fuente

Requiere [Rust](https://rustup.rs), [Node.js](https://nodejs.org) y las Command Line Tools de Xcode.

```bash
git clone https://github.com/Zhili1004/MoleUI.git
cd MoleUI
npm install
npx tauri build                                    # arquitectura actual
npx tauri build --target universal-apple-darwin    # universal (Intel + Apple Silicon)
```

Consulta [`scripts/`](scripts) para los ayudantes de firma y notificación.

## 🧩 Cómo funciona

MoleUI es una aplicación [Tauri 2](https://tauri.app): un backend en Rust con un frontend de WebView del sistema (HTML/CSS/JS puro, sin frameworks de frontend). Controla la CLI `mole` incluida como un proceso secundario — `--dry-run` genera una lista de limpieza estructurada que se convierte en una interfaz comprobable, la salida JSON de `status` / `analyze` alimenta el panel de control y el mapa del disco, y las operaciones a nivel de sistema elevan el diálogo de autorización nativo de macOS a través de `SUDO_ASKPASS`. La propia CLI de Mole está empaquetada en su totalidad dentro de `src-tauri/resources/mole-dist/`.

## 🙏 Créditos y Licencia

MoleUI está sobre los hombros de [**tw93/Mole**](https://github.com/tw93/Mole). Un cordial agradecimiento a [@tw93](https://github.com/tw93) y a cada contribuidor de Mole por crear una herramienta open-source tan excelente.

- **MoleUI** (el código propio de este proyecto) está liberado como open-source bajo **GPL-3.0**, en línea con Mole upstream.
- Este repositorio **incluye la CLI de Mole** (bajo [`src-tauri/resources/mole-dist/`](src-tauri/resources/mole-dist)); su código fuente proviene de la rama `main` del repositorio de Mole en el commit [`634433d`](https://github.com/tw93/Mole/commit/634433d921e2), también con licencia **GPL-3.0**, preservando intactos los `LICENSE` y `TRADEMARK.md` originales. El código fuente correspondiente es ese commit upstream.
- El uso del nombre y marcas "Mole" sigue la [política de marcas registradas](https://github.com/tw93/Mole/blob/main/TRADEMARK.md) upstream. MoleUI es un proyecto comunitario independiente, **no afiliado ni avalado** por el autor original.

Consulta [LICENSE](LICENSE) para la licencia completa y [NOTICE](NOTICE) para detalles de terceros.

MoleUI es gratuito y open-source. Si te ahorró algo de espacio en disco, puedes ☕ [invitarme a un café](https://buymeacoffee.com/zhili1004) — es completamente opcional. Y por favor, no olvides darledalle una estrella a [Mole](https://github.com/tw93/Mole) también.

---

<a name="中文"></a>

## Español (Sección original en chino中文)

**MoleUI** es una interfaz gráfica nativa para macOS del popular proyecto open-source [tw93/Mole](https://github.com/tw93/Mole) (más de 55.000 Stars 🌟 en GitHub). Mole en sí es una poderosa herramienta de línea de comandos para limpiar Mac: elimina archivos basura, libera espacio de almacenamiento, desinstala aplicaciones y optimiza el estado del sistema; MoleUI le pone una elegante y fácil de usar envoltura de "vidrio líquido", convirtiendo una herramienta predominantemente de línea de comandos en una **Mac App lista para usar y accesible para todos**.

> ❤️ **Un tributo al autor original [@tw93](https://github.com/tw93):** MoleUI es solo una capa gráfica; todo el poder real de limpieza proviene de Mole. Si te ha sido útil, por favor ve [a darle una estrella al proyecto original](https://github.com/tw93/Mole).

### ✨ Características

- **🖥 Universal Intel / Apple Silicon** —— —— —— un solo paqueteinstalinstalador soporta ambas arquitecturas de Mac
- **🦀 Escrito en Rust, extremadamente ligero** —— basado en Tauri, usa el WebView del sistema, el instalador < 13 MB
- **🔒 Privacidad prioritaria** —— no sube ningún dato, sin procesos en segundo plano, toda la limpieza se realiza localmente, solo se accede a la red cuando activamente "se buscan actualizaciones"
- **🧹 Cubre todas las capacidades de Mole** —— limpieza profunda (caché / registros / datos del navegador / archivos huérfanos), desinstalación de aplicaciones (incluidos residuos, por defecto a la Papelera para ser recuperable), optimización del sistema, limpieza de artefactos de proyecto (`node_modules`, `target`, etc.), limpieza de instaladores, análisis visual del disco, estado del sistema en tiempo real, historial de limpieza
- **🎯 Escanear → marcar → limpiar** —— al entrar en un módulo se escanea automáticamente, los resultados se muestran agrup  categorizados con tamaños y casillas de verificación individuales, los directorios desmarcados se añaden automáticamente a la lista blanca; la limpieza a nivel de sistema usa el **diálogo de autorización nativo de macOS** (compatible con Touch ID), nunca se escribe la contraseña en la terminal
- **🌗 Bilingüe + claro/oscuro automático** —— sigue al sistema, cambio de idioma con un clic en la barra lateral
- **📦 Firmado y notariado oficialmente** —— Firmado con ID de Desarrollador + notificado por Apple, listo para usar al descargarlo, sin拦截 de "desarrollador no identificado"
- **⌨️ Modo avanzado** —— se mantiene la terminal interactiva completa de `mole` para usuarios expertos avanzados

### 📥 Instalación

1. Descarga el último `MoleUI_x.y.z_universal.dmg` en [Releases](../../releases)
2. Abre el DMG y arrastra **MoleUI** a "Aplicaciones"
3. Ábrelo directamente — **la CLI de Mole está integrada en la App, no hace falta instalar nada más**

> MoleUI incluye  Mole integrado y funciona de serie. Si ya instalaste `mole` en tu sistema vía Homebrew, etc., MoleUI preferirá esa versión del sistema.

### 🔨 Compilar desde el código fuente

Requiere [Rust](https://rustup.rs), [Node.js](https://nodejs.org), Command Line Tools de Xcode.

```bash
git clone https://github.com/Zhili1004/MoleUI.git
cd MoleUI
npm install
npx tauri build                                    # arquitectura actual
npx tauri build --target universal-apple-darwin    # universal (Intel + Apple Silicon)
```

Los scripts de firma / notificación están en [`scripts/`](scripts).

### 🧩 Cómo funciona

MoleUI es una aplicación [Tauri 2](https://tauri.app): backend en Rust + frontend de WebView del sistema (HTML/CSS/JS puro nativo, sin frameworks de frontend). Llama al `mole` de línea de comandos integrado como un proceso secund secund hijo —— —— `--dry-run` obtiene una lista estructur  estructurada de limpieza para renderizar una lista comprobable, usa la salida JSON de `status` / `analyze` para alimentar el panel de control y el análisis del disco, las operaciones a nivel de sistema activan el cuadro de autorización nativo de macOS a través de `SUDO_ASKPASS`. La CLI de Mole está completamente empaquetada dentro de `src-tauri/resources/mole-dist/`.

### 🙏 Créd  Agradecimientos y Licencia

MoleUI se apoya sobre [**tw93/Mole**](https://github.com/tw93/Mole), agradeciendo profundamente a [@tw93](https://github.com/tw93) y a todos los contribuyentes de Mole por crear una herramienta open-source tan excelente.

- **MoleUI** (el código propio de este proyecto) es open-source bajo la licencia **GPL-3.0**, manteniendo la coherencia con Mole upstream.
- Este repositorio **incluye la CLI de Mole** (ubicada en [`src-tauri/resources/mole-dist/`](src-tauri/resources/mole-dist)), cuyo código fuente proviene de la rama `main` del repositorio de Mole en el commit [`634433d`](https://github.com/tw93/Mole/commit/634433d921e2), también licenci licenciado bajo **GPL-3.0**, manteniendo intactos el `LICENSE` y `TRADEMARK.md` originales. El código fuente correspondiente es ese commit upstream.
- El uso de los nombres / marcas "Mole" sigue la [política de marcas registradas](https://github.com/tw93/Mole/blob/main/TRADEMARK.md) upstream. MoleUI es un proyecto comunitario independiente, **sin relación de dependencia ni respaldo** del autor original.

La licencia completa está en [LICENSE](LICENSE) y los detalles de terceros en [NOTICE](NOTICE).

MoleUI es gratuito y open-source de por vida. Si te ahorró espacio en disco, eres bienvenido ☕ [invitarme a un café](https://buymeacoffee.com/zhili1004) (completamente voluntario). También recuerda darle una estrella a [Mole](https://github.com/tw93/Mole).
