//! Mirrors the official NAppGUI `demo/guihello/dateviews.c` example.

use nappgui::osapp::*;
use nappgui::prelude::*;

struct App {
    _window: Window,
}

impl AppHandler for App {
    fn create() -> Self {
        let panel = Panel::new();
        let layout1 = Layout::new(3, 3);
        let layout2 = Layout::new(1, 1);

        let label1 = Label::new();
        let label2 = Label::new();
        let label3 = Label::new();
        let label4 = Label::new();
        label1.set_text("Natural size");
        label2.set_text("Expanded");
        label3.set_text("Reduced");
        label4.set_text("No selection");

        let dateview1 = DateView::new();
        let dateview2 = DateView::new();
        let dateview3 = DateView::new();

        let on_select = move |e: &DateEvent| {
            label4.set_text(&e.date.format("%Y-%m-%d"));
        };
        dateview1.set_on_select_handler(on_select);
        dateview2.set_on_select_handler(on_select);
        dateview3.set_on_select_handler(on_select);

        layout1.set_control(0, 0, label1);
        layout1.set_control(1, 0, label2);
        layout1.set_control(2, 0, label3);
        layout1.set_control(0, 1, dateview1);
        layout1.set_control(1, 1, dateview2);
        layout1.set_control(2, 1, layout2);
        layout1.set_control(0, 2, label4);
        layout2.set_control(0, 0, dateview3);

        layout1.set_horizontal_size(1, 300.0);
        layout1.set_vertical_size(1, 400.0);
        layout2.set_horizontal_size(0, 150.0);
        layout2.set_vertical_size(0, 120.0);
        layout1.set_vertical_align(0, 1, Align::Left);
        layout1.set_vertical_align(2, 1, Align::Left);
        layout1.set_horizontal_margin(0, 10.0);
        layout1.set_horizontal_margin(1, 10.0);
        layout1.set_vertical_margin(0, 5.0);
        layout1.set_vertical_margin(1, 10.0);
        layout1.set_margin(10.0, 10.0, 10.0, 10.0);
        panel.add_layout(layout1);

        let window = Window::new();
        window.set_panel(panel);
        window.set_title("DateView Demo");
        window.set_on_close_handler(|_| finish());
        window.show();

        Self { _window: window }
    }
}

fn main() {
    osmain::<App>();
}
