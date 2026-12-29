use crate::res::*;
use nappgui::prelude::*;

pub fn vpadding() -> Panel {
    let panel = Panel::new();
    let layout = Layout::new(1, 6);

    let bg = Color::rgb(196, 247, 247);

    let edit1 = Edit::new();
    let edit2 = Edit::new();
    let edit3 = Edit::new();

    edit1.set_text("Edit with default padding");
    edit2.set_text("Edit with zero padding");
    edit3.set_text("Edit with high padding");

    edit1.set_background_color(bg);
    edit2.set_background_color(bg);
    edit3.set_background_color(bg);

    let button1 = Button::new();
    button1.set_text("Button with default padding");
    let button2 = Button::new();
    button2.set_text("Button with zero padding");
    let button3 = Button::new();
    button3.set_text("Button with high padding");

    let font = Font::system(20.0, FontStyle::Normal);
    button2.set_font(&font);

    button1.set_image(gui_image(FOLDER24_PNG));
    button2.set_image(gui_image(FOLDER24_PNG));
    button3.set_image(gui_image(FOLDER24_PNG));

    edit2.set_vpadding(0.0);
    edit3.set_vpadding(20.0);
    button2.set_vpadding(0.0);
    button3.set_vpadding(20.0);
    layout.set_control(0, 0, edit1);
    layout.set_control(0, 1, edit2);
    layout.set_control(0, 2, edit3);
    layout.set_control(0, 3, button1);
    layout.set_control(0, 4, button2);
    layout.set_control(0, 5, button3);
    layout.set_horizontal_size(0, 250.0);
    layout.set_vertical_margin(0, 5.0);
    layout.set_vertical_margin(1, 5.0);
    layout.set_vertical_margin(2, 5.0);
    layout.set_vertical_margin(3, 5.0);
    layout.set_vertical_margin(4, 5.0);

    panel.add_layout(layout);
    panel
}
