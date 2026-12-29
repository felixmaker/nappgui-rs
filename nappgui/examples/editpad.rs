//! Mirrors the official NAppGUI `demo/guihello/editpad.c` example.

use nappgui::osapp::*;
use nappgui::prelude::*;

struct App {
    _window: Window,
}

impl AppHandler for App {
    fn create() -> Self {
        let panel = Panel::new();
        let layout = Layout::new(1, 3);
        let edit1 = Edit::new();
        let edit2 = Edit::new();
        let edit3 = Edit::new();
        let bg = gui_alt_color(Color::rgb(192, 255, 255), Color::rgb(48, 112, 112));

        edit1.set_text("Edit with default padding");
        edit2.set_text("Edit with zero padding");
        edit3.set_text("Edit with high padding");
        edit1.set_background_color(bg);
        edit2.set_background_color(bg);
        edit3.set_background_color(bg);
        edit2.set_vpadding(0.0);
        edit3.set_vpadding(30.0);

        layout.set_control(0, 0, edit1);
        layout.set_control(0, 1, edit2);
        layout.set_control(0, 2, edit3);
        layout.set_horizontal_size(0, 250.0);
        layout.set_vertical_margin(0, 5.0);
        layout.set_vertical_margin(1, 5.0);
        layout.set_margin(10.0, 10.0, 10.0, 10.0);
        panel.add_layout(layout);

        let window = Window::new();
        window.set_panel(panel);
        window.set_title("Edit Padding Demo");
        window.set_on_close_handler(|_| finish());
        window.show();

        Self { _window: window }
    }
}

fn main() {
    osmain::<App>();
}
