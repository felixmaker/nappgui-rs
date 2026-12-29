# nappgui-sys

Raw Rust FFI bindings and static CMake build script for [NAppGUI](https://nappgui.com/) ([`frang75/nappgui_src`](https://github.com/frang75/nappgui_src)).

> For most applications, use the higher-level [`nappgui`](../nappgui/README.md) crate instead.

---

## Bundled Source

- **Upstream:** <https://github.com/frang75/nappgui_src>
- **Version:** `1.7.0.7497` (development snapshot; commit `e6e7df24d7fb37125eadffda6d6cdf8df4aa37b9`, synced 2026-12-24)
- **Details:** See [UPSTREAM.md](./UPSTREAM.md)

Ensure the submodule is initialized before building:

```bash
git submodule update --init --recursive
```

---

## Requirements & Linking

The `build.rs` script compiles the bundled `nappgui_src` submodule via CMake and links the static libraries (`core`, `draw2d`, `geom2d`, `gui`, `inet`, `osapp`, `osbs`, `osgui`, `sewer`, `encode`, and `ogl3d` when built) with platform-specific dependencies:

| Platform | Requirements | Linked System Libraries |
| :--- | :--- | :--- |
| **Windows (MSVC)** | CMake, Windows SDK | Win32 system libs + `WebView2LoaderStatic` & `version` (auto-linked when present in the build output) |
| **macOS** | CMake, Xcode CLT | `Foundation`, `CoreGraphics`, `AppKit`, `UniformTypeIdentifiers`, `WebKit`, `objc` |
| **Linux** | CMake, `pkg-config`, GTK3 dev (`libgtk-3-dev`) | GTK3 / Cairo / Pango / GLib libs discovered via `pkg-config --libs gtk+-3.0` (`WebKitGTK` is loaded dynamically via `dlopen` at runtime) |

---

## Regenerating Bindings

On Windows, after installing `bindgen-cli` and `libclang`, regenerate the bindings from this directory with:

```bat
bind.bat
```

## License

Dual-licensed under **Apache-2.0 OR MIT**.
Upstream NAppGUI is licensed under the MIT License.
