# nappgui

High-level Rust bindings to [NAppGUI](https://nappgui.com/), a lightweight cross-platform desktop UI SDK built in ANSI C90 on top of native OS APIs (Win32, Cocoa/AppKit, GTK3).

> **Status:** Under active development (`0.4.0`). APIs may change before `1.0`.

![nappgui-rs Examples Showcase](../docs/images/examples_showcase.png)

---

## Modules

| Module | Description |
| :--- | :--- |
| `core` | Non-graphical utilities: `Date`, `Mask`, `RegEx`, `Stream`, `ResPack`, `KeyBuffer`, `Event`, `NappguiString`, and `dbind`. |
| `draw_2d` | 2D graphics types and drawing APIs: `Color`, `DCtx`, `Font`, `Image`, `Palette`, `PixBuf`, `Point2D`, `Size2D`, `Rect2D`, `Transformation2D`. |
| `gui` | Desktop UI controls, containers, menus, windows, events, and global helpers (`gui_image`, `gui_text`, `gui_file`, `gui_respack`, `gui_language`). |
| `osapp` | Application lifecycle trait (`AppHandler`) and message-loop entry point (`osmain`, `finish`, `open_url`). |
| `inet` | HTTP/HTTPS client and cookie helpers (`Request`). |
| `types` | Strongly typed enums and `bitflags` wrapping NAppGUI C constants. |
| `error` | Error types (`NappguiError`, `NappguiErrorKind`). |

Procedural macros re-exported from `nappgui` (and `nappgui::prelude`):
- `nappgui_ui!` — compile-time declarative XML UI builder ([reference](../docs/xml-ui.md))
- `include_resource!` — compile-time resource directory embedding (`.msg`, images, files)

---

## Requirements

- **Rust:** `1.88.0` or later
- **Git:** initialize the `nappgui-sys/nappgui_src` submodule
- **CMake:** builds the bundled NAppGUI static libraries
- **Windows:** MSVC toolchain + Windows SDK
- **macOS:** Xcode Command Line Tools (`WebKit.framework` is linked automatically)
- **Linux:** `pkg-config` + GTK3 development libraries (`libgtk-3-dev`); `WebKitGTK` is loaded dynamically at runtime for `WebView`

---

## Example

```no_run
use nappgui::osapp::*;
use nappgui::prelude::*;

struct App {
    _window: Window,
}

impl AppHandler for App {
    fn create() -> Self {
        let clicks = std::rc::Rc::new(std::cell::RefCell::new(0));

        let panel = Panel::new();
        let layout = Layout::new(1, 3);
        let label = Label::new();
        label.set_text("Hello, I'm a label.");
        let button = Button::new();
        button.set_text("Click Me!");
        let text = TextView::new();

        layout.set_control(0, 0, label);
        layout.set_control(0, 1, button);
        layout.set_control(0, 2, text);
        layout.set_horizontal_size(0, 250.0);
        layout.set_vertical_size(2, 100.0);
        layout.set_margin(5.0, 5.0, 5.0, 5.0);
        layout.set_vertical_margin(0, 5.0);
        layout.set_vertical_margin(1, 5.0);

        button.set_on_click_handler(move |_params| {
            text.write(&format!("Button click {}\n", clicks.borrow()));
            *clicks.borrow_mut() += 1;
        });

        panel.add_layout(layout);

        let window = Window::new();
        window.set_panel(panel);
        window.set_title("Hello, World!");
        window.set_origin(500.0, 200.0);
        window.set_on_close_handler(|_| finish());

        window.show();

        Self { _window: window }
    }
}

fn main() {
    osmain::<App>();
}
```

For declarative XML UIs, see the [XML UI Reference](../docs/xml-ui.md) and run:

```bash
cargo run -p nappgui --example hello_xml
cargo run -p nappgui --example xml_full_api
cargo run -p nappgui --example guihello
```

---

## Bundled SDK Version

- **NAppGUI:** `1.7.0.7497` (upstream commit `e6e7df24`, synchronized 2026-12-24)
- **Migration Guide:** [docs/migration-0.4.md](../docs/migration-0.4.md)
- **Upstream Docs:** <https://nappgui.com/en/home/web/home.html>

## License

Licensed under the **MIT License**.
