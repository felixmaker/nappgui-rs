use nappgui::prelude::*;

pub fn subpanels() -> Panel {
    let panel1 = Panel::new();
    let panel2 = Panel::new();
    let layout1 = Layout::new(2, 2);
    let layout2 = Layout::new(2, 2);
    let label1 = Label::new();
    label1.set_text("Main Panel");
    let label2 = Label::new();
    label2.set_text("Sub Panel");
    let button = Button::new();
    button.set_text("Push Button");
    let slider = Slider::new();
    let edit = Edit::new();
    edit.set_text("EditBox");

    layout2.set_control(0, 0, label2);
    layout2.set_control(0, 1, button);
    layout2.set_control(1, 1, slider);

    layout2.set_horizontal_size(1, 150.0);
    layout2.set_horizontal_margin(0, 10.0);
    layout2.set_vertical_margin(0, 10.0);
    layout2.set_margin(5.0, 10.0, 10.0, 10.0);

    layout2.set_border_color(Color::rgba(158, 158, 158, 1));
    
    panel2.add_layout(layout2);

    layout1.set_control(0, 0, label1);
    layout1.set_control(1, 1, edit);
    layout1.set_control(0, 1, panel2);

    layout1.set_horizontal_size(1, 150.0);
    layout1.set_horizontal_margin(0, 10.0);
    layout1.set_vertical_margin(0, 10.0);
    layout1.set_margin(5.0, 10.0, 10.0, 10.0);

    panel1.add_layout(layout1);

    panel1
}