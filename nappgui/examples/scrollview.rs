//! Mirrors the official NAppGUI `demo/guihello/scrollview.c` example.

use std::cell::Cell;
use std::rc::Rc;

use nappgui::osapp::*;
use nappgui::prelude::*;

struct App {
    _window: Window,
}

impl AppHandler for App {
    fn create() -> Self {
        let content_size = Rc::new(Cell::new((256.0_f32, 256.0_f32)));

        let panel = Panel::new();
        let layout1 = Layout::new(1, 2);
        let layout2 = Layout::new(2, 2);

        let view = View::new_scroll();
        view.set_size(256.0, 256.0);
        view.set_content_size(
            nappgui_sys::S2Df {
                width: 256.0,
                height: 256.0,
            },
            nappgui_sys::S2Df {
                width: 10.0,
                height: 10.0,
            },
        );
        view.set_on_draw_handler(|e| {
            e.context.clear(Color::rgb(220, 60, 60));
        });
        view.set_on_wheel_handler(|e| {
            println!("wheel: pos=({}, {}) delta=({}, {})", e.lx, e.ly, e.dx, e.dy);
        });

        let radio1 = Button::new_radio();
        let radio2 = Button::new_radio();
        let radio3 = Button::new_radio();
        let radio4 = Button::new_radio();
        radio1.set_text("Full fix (256x256)");
        radio2.set_text("Vertical fix (512x256)");
        radio3.set_text("Horizontal fix (256x512)");
        radio4.set_text("No fix (512x512)");
        radio1.set_state(GuiState::On);

        let cs = content_size.clone();
        radio1.set_on_click_handler(move |e| {
            let (w, h) = match e.index {
                0 => (256.0, 256.0),
                1 => (512.0, 256.0),
                2 => (256.0, 512.0),
                _ => (512.0, 512.0),
            };
            cs.set((w, h));
            view.set_content_size(
                nappgui_sys::S2Df {
                    width: w,
                    height: h,
                },
                nappgui_sys::S2Df {
                    width: 10.0,
                    height: 10.0,
                },
            );
            view.update();
        });

        layout2.set_control(0, 0, radio1);
        layout2.set_control(1, 0, radio2);
        layout2.set_control(0, 1, radio3);
        layout2.set_control(1, 1, radio4);
        layout2.set_horizontal_margin(0, 10.0);
        layout2.set_vertical_margin(0, 5.0);

        layout1.set_control(0, 0, layout2);
        layout1.set_control(0, 1, view);
        layout1.set_horizontal_align(0, 0, Align::Left);
        layout1.set_vertical_margin(0, 10.0);
        layout1.set_margin(10.0, 10.0, 10.0, 10.0);
        panel.add_layout(layout1);

        let window = Window::new();
        window.set_panel(panel);
        window.set_title("ScrollView Demo");
        window.set_on_close_handler(|_| finish());
        window.show();

        Self { _window: window }
    }
}

fn main() {
    osmain::<App>();
}
