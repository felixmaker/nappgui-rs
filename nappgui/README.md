# nappgui-rs

Rust bindings to NAppGUI

NAppGUI is a professional SDK to build cross-platform desktop applications using The C Programming Language (ANSI C90). NAppGUI has built as a lightweight layer on top of the operating system native APIs, that allows create portable programs extremelly fast and small without any external dependency.

See [frang75/nappgui_src](https://github.com/frang75/nappgui_src) and its [home page](https://nappgui.com/) for more information.

**This crate is under development and is not ready for production use.**


## Requirements

 - Rust 1.88.0 or later
 - Git: initialize the NAppGUI source submodule
 - CMake: for building the NAppGui static library
 - Windows SDK: only needed when using MSVC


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
        label.set_text("Hello, I'm a label");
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


## Version 0.4.0

Bundled SDK: NAppGUI 1.7.0.7270 development snapshot. See the repository
[migration guide](../docs/migration-0.4.md).
