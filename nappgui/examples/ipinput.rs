//! Mirrors the official NAppGUI `demo/guihello/ipinput.c` example.

use nappgui::osapp::*;
use nappgui::prelude::*;

struct App {
    _window: Window,
}

impl AppHandler for App {
    fn create() -> Self {
        let window = Window::new();
        let panel = Panel::new();
        let layout1 = Layout::new(7, 1);
        let layout2 = Layout::new(1, 3);

        let edits: [Edit; 4] = std::array::from_fn(|_| Edit::new());
        for edit in &edits {
            edit.set_width(50.0);
            let win = window;
            edit.set_on_filter_handler(move |e| {
                let digits: String = e
                    .text
                    .chars()
                    .filter(|c| c.is_ascii_digit())
                    .take(3)
                    .collect();
                if digits.len() == 3 {
                    win.next_tabstop();
                }
                TextFilterEvent {
                    apply: true,
                    current_position: digits.len() as u32,
                    text: digits,
                }
            });
        }

        let dot1 = Label::new();
        let dot2 = Label::new();
        let dot3 = Label::new();
        dot1.set_text(".");
        dot2.set_text(".");
        dot3.set_text(".");

        let connect = Button::new();
        let exit = Button::new();
        connect.set_text("Connect");
        exit.set_text("Exit");
        exit.set_on_click_handler(|_| {
            finish();
        });

        let [e0, e1, e2, e3] = edits;
        connect.set_on_click_handler(move |_| {
            println!(
                "Connecting to {}.{}.{}.{}",
                e0.text(),
                e1.text(),
                e2.text(),
                e3.text()
            );
        });

        layout1.set_control(0, 0, e0);
        layout1.set_control(1, 0, dot1);
        layout1.set_control(2, 0, e1);
        layout1.set_control(3, 0, dot2);
        layout1.set_control(4, 0, e2);
        layout1.set_control(5, 0, dot3);
        layout1.set_control(6, 0, e3);

        layout2.set_control(0, 0, layout1);
        layout2.set_control(0, 1, connect);
        layout2.set_control(0, 2, exit);
        layout2.set_vertical_margin(0, 5.0);
        layout2.set_vertical_margin(1, 5.0);
        layout2.set_margin(10.0, 10.0, 10.0, 10.0);
        panel.add_layout(layout2);

        window.set_panel(panel);
        window.set_title("IP Input Demo");
        window.set_on_close_handler(|_| finish());
        window.show();

        Self { _window: window }
    }
}

fn main() {
    osmain::<App>();
}
