//! Mirrors the official NAppGUI `demo/guihello/tabctrls.c` example.

use nappgui::osapp::*;
use nappgui::prelude::*;

struct App {
    _window: Window,
}

impl AppHandler for App {
    fn create() -> Self {
        let panel = Panel::new();
        let root = Layout::new(2, 2);
        let controls = Layout::new(1, 5);
        let log = TextView::new();
        log.set_size(320.0, 140.0);

        let tabs_top = Tabs::new(GuiPosition::Top);
        let tabs_bottom = Tabs::new(GuiPosition::Bottom);
        let tabs_left = Tabs::new(GuiPosition::Left);
        let tabs_right = Tabs::new(GuiPosition::Right);

        for (name, tab) in [
            ("Top", tabs_top),
            ("Bottom", tabs_bottom),
            ("Left", tabs_left),
            ("Right", tabs_right),
        ] {
            tab.add("English", None);
            tab.add("Español", None);
            tab.set_selected(0);
            let log_ref = log;
            tab.set_on_select_handler(move |e| {
                log_ref.write(&format!("{name} Tabs OnSelect {} '{}'\n", e.index, e.text));
                log_ref.scroll_caret();
            });
        }

        let btn_add = Button::new();
        let btn_ins = Button::new();
        let btn_del = Button::new();
        let btn_clear = Button::new();
        let btn_sel = Button::new();
        btn_add.set_text("Add tab");
        btn_ins.set_text("Insert tab");
        btn_del.set_text("Delete tab 0");
        btn_clear.set_text("Clear tabs");
        btn_sel.set_text("Log selected");

        let all_tabs = [tabs_top, tabs_bottom, tabs_left, tabs_right];
        btn_add.set_on_click_handler(move |_| {
            for t in all_tabs {
                t.add("Français", None);
            }
        });
        btn_ins.set_on_click_handler(move |_| {
            for t in all_tabs {
                t.insert(0, "Deutsch", None);
            }
        });
        btn_del.set_on_click_handler(move |_| {
            for t in all_tabs {
                if t.count() > 0 {
                    t.delete(0);
                }
            }
        });
        btn_clear.set_on_click_handler(move |_| {
            for t in all_tabs {
                t.clear();
            }
        });
        btn_sel.set_on_click_handler(move |_| {
            log.write(&format!(
                "Selected: top={:?} bottom={:?} left={:?} right={:?}\n",
                tabs_top.selected(),
                tabs_bottom.selected(),
                tabs_left.selected(),
                tabs_right.selected()
            ));
            log.scroll_caret();
        });

        controls.set_control(0, 0, btn_add);
        controls.set_control(0, 1, btn_ins);
        controls.set_control(0, 2, btn_del);
        controls.set_control(0, 3, btn_clear);
        controls.set_control(0, 4, btn_sel);
        controls.set_vertical_margin(0, 4.0);
        controls.set_vertical_margin(1, 4.0);
        controls.set_vertical_margin(2, 4.0);
        controls.set_vertical_margin(3, 4.0);

        let tabs_grid = Layout::new(2, 2);
        tabs_grid.set_control(0, 0, tabs_top);
        tabs_grid.set_control(1, 0, tabs_bottom);
        tabs_grid.set_control(0, 1, tabs_left);
        tabs_grid.set_control(1, 1, tabs_right);
        tabs_grid.set_horizontal_margin(0, 10.0);
        tabs_grid.set_vertical_margin(0, 10.0);

        root.set_control(0, 0, tabs_grid);
        root.set_control(1, 0, controls);
        root.set_control(0, 1, log);
        root.set_horizontal_margin(0, 10.0);
        root.set_vertical_margin(0, 10.0);
        root.set_margin(10.0, 10.0, 10.0, 10.0);
        panel.add_layout(root);

        let window = Window::new();
        window.set_panel(panel);
        window.set_title("Tabs Demo");
        window.set_on_close_handler(|_| finish());
        window.show();

        Self { _window: window }
    }
}

fn main() {
    osmain::<App>();
}
