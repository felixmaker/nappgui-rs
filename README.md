# nappgui-rs

[![Rust MSRV](https://img.shields.io/badge/rustc-1.88%2B-orange.svg)](https://www.rust-lang.org/)
[![NAppGUI](https://img.shields.io/badge/NAppGUI-1.7.0.7497-blue.svg)](https://github.com/frang75/nappgui_src)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](./nappgui/Cargo.toml)

Safe(r), ergonomic Rust bindings to [NAppGUI](https://nappgui.com/) — a lightweight, cross-platform desktop UI SDK built in ANSI C90 on top of native OS APIs (Win32, Cocoa/AppKit, GTK3) — plus a declarative XML UI macro (`nappgui_ui!`), compile-time resource embedding (`include_resource!`), and data binding (`#[derive(DataBind)]`).

> **Status:** `nappgui-rs` is under active development (v0.4.0). APIs may change before 1.0.

---

## Showcase

All 14 GUI examples rendered live on Linux (GTK3 / X11 via `Xvfb` + `openbox`):

![nappgui-rs Examples Showcase](docs/images/examples_showcase.png)

---

## Workspace Crates

| Crate | Version | Role |
| :--- | :--- | :--- |
| [`nappgui`](./nappgui/README.md) | `0.4.0` | High-level Rust wrapper over NAppGUI (`core`, `draw_2d`, `gui`, `osapp`, `inet`) and re-exported macros. |
| [`nappgui-macros`](./nappgui-macros/README.md) | `0.3.0` | Internal proc-macro crate providing `ui!` (`nappgui_ui!`), `include_resource!`, and `#[derive(DataBind)]`. |
| [`nappgui-sys`](./nappgui-sys/README.md) | `0.4.0` | Raw FFI bindings and CMake build script for the pinned `nappgui_src` submodule. |

---

## Highlights

- **Native look & small binaries:** Wraps Win32 (Windows), AppKit (macOS), and GTK3 (Linux) via NAppGUI's C SDK with no heavy runtime.
- **Declarative XML UI (`nappgui_ui!`):** Define windows, panels, grid layouts, menus, tabs, tables, date views, masks, and `setter_*` event handlers at compile time. See the [XML UI Reference](docs/xml-ui.md).
- **Resource Embedding (`include_resource!`):** Embed localized `.msg` string tables, images, and raw files directly into your binary.
- **Data Binding (`#[derive(DataBind)]`):** Bind Rust struct fields (`NappguiString`, `NappguiInt`/`i32`, `NappguiReal`/`f32`, `NappguiBoolean`/`bool`) directly to UI controls.
- **NAppGUI 1.7.0.7497 Support:** Synced with upstream commit `e6e7df24` (2026-12-20), including `Date`, `Mask`, `DateView`, `Tabs`, tree tables, theme services, formatted text, and `WebView` linking fixes.

---

## Quick Start

### 1. Clone with submodules

```bash
git clone --recursive https://github.com/felixmaker/nappgui-rs.git
cd nappgui-rs
```

If already cloned:

```bash
git submodule update --init --recursive
```

### 2. Declarative XML UI example

```rust
use std::cell::Cell;
use std::rc::Rc;

use nappgui::osapp::*;
use nappgui::prelude::*;

nappgui_ui!(
    r#"
    <UI mod="ui">
        <HelloWindow inherits="Window" title="Hello, World!" origin="500.0,200.0">
            <Panel>
                <layout rows="3">
                    <cell for="label" column="0" row="0" />
                    <cell for="button" column="0" row="1" />
                    <cell for="textview" column="0" row="2" />
                </layout>
                <label name="label" text="Hello, world!" />
                <button name="button" text="Click me!" font-size="16.0" font-style="bold" on-click="button_click" />
                <textview name="textview" write="click" />
            </Panel>
        </HelloWindow>
    </UI>
    "#
);

struct App;

impl AppHandler for App {
    fn create() -> Self {
        let click = Rc::new(Cell::new(0));
        let window = HelloWindow::new();
        window.setter_button_click(move |_| {
            click.set(click.get() + 1);
            window.setter_click(&format!("Click: {}\n", click.get()));
        });
        window.set_on_close_handler(|_| finish());
        window.show();
        Self
    }
}

fn main() {
    osmain::<App>();
}
```

### 3. Build & run examples

```bash
cargo run -p nappgui --example hello_xml
cargo run -p nappgui --example guihello
cargo run -p nappgui --example xml_full_api
```

---

## Requirements

| Requirement | Notes |
| :--- | :--- |
| **Rust** | `1.88.0` or later (MSRV) |
| **Git** | Required to fetch the `nappgui-sys/nappgui_src` submodule |
| **CMake** | Required to compile the bundled NAppGUI static libraries |
| **Windows** | MSVC toolchain and Windows SDK (WebView2 loader is linked automatically when present) |
| **macOS** | Xcode Command Line Tools (`Foundation`, `CoreGraphics`, `AppKit`, `UniformTypeIdentifiers`, `WebKit`) |
| **Linux** | `pkg-config` and GTK3 development files (e.g. `libgtk-3-dev`); `WebKitGTK` (`libwebkit2gtk-4.1.so.0` / `4.0.so.37` / `3.0.so.25`) is loaded dynamically at runtime for `WebView` |

---

## Examples

| Example | Description |
| :--- | :--- |
| `hello` | Basic window with label, button, and text log |
| `hello_xml` | Same window declared with `nappgui_ui!` XML macro |
| `ok` | Window with menu bar, button, and text view |
| `dialog` | Native directory, open file, save file, and color dialogs |
| `dbind` | Two-way data binding with `#[derive(DataBind)]` |
| `dateviews` | `DateView` calendar controls (natural, expanded, reduced) |
| `editpad` | `Edit` controls with custom vertical padding |
| `ipinput` | Multi-field IPv4 input with filtering and auto-advance |
| `mask_edit` | Positional and numeric `Mask` validation (date, phone, EU currency) |
| `scrollview` | Custom `View` with configurable scrolling modes |
| `tabctrls` | `Tabs` controls on top, bottom, left, and right edges |
| `tabs_xml` | Declarative `Tabs` created via `nappgui_ui!` |
| `xml_full_api` | Comprehensive XML showcase covering all supported controls and events |
| `guihello` | 24-panel port of NAppGUI's classic GUI basics demo |
| `gui_api_smoke` | Non-interactive API smoke test (skips `gui_device()` on Linux GTK3) |

---

## Documentation

- [XML UI Reference](docs/xml-ui.md) — supported tags, attributes, value formats, and generated `setter_*` handlers.
- [Migration Guide (0.4.0)](docs/migration-0.4.md) — ownership changes, unsafe entry points, and upstream API updates.
- [Upstream Sync Info](nappgui-sys/UPSTREAM.md) — pinned `nappgui_src` commit and bindgen notes.
- [Official NAppGUI Docs](https://nappgui.com/en/home/web/home.html) — upstream C SDK documentation.

Generate local Rust API docs with:

```bash
cargo doc --no-deps -p nappgui -p nappgui-macros --open
```

---

## License

`nappgui` is licensed under the **MIT License**. `nappgui-sys` is dual-licensed under **Apache-2.0 OR MIT**.
Upstream NAppGUI is licensed under the MIT License by Francisco Garcia Collado.
