use nappgui::prelude::*;

const ROWS: u32 = 100;

pub fn scrollpanel() -> Panel {
    let panel = Panel::new_scroll(false, true);
    let layout = Layout::new(3, ROWS);
    let margin = 16.0_f32;
    panel.set_size(-1.0, 400.0);
    for i in 0..ROWS {
        let label = Label::new();
        label.set_text(&format!("User {}", i + 1));
        let button = Button::new();
        button.set_text(&format!("Name of User {}", i + 1));
        let edit = Edit::new();
        edit.set_text(&format!("Edit {}", i + 1));
        layout.set_control(0, i, label);
        layout.set_control(1, i, edit);
        layout.set_control(2, i, button);
    }

    for i in 0..ROWS {
        layout.set_vertical_margin(i, 5.0);
    }

    layout.set_horizontal_margin(0, 10.0);
    layout.set_horizontal_margin(1, 10.0);
    layout.set_horizontal_size(1, 150.0);
    layout.set_margin(0.0, margin, 0.0, 0.0);
    panel.add_layout(layout);
    panel
}
