use nappgui::prelude::*;

fn updown_layout() -> Layout {
    let layout = Layout::new(2, 1);
    let label = Label::new();
    label.set_text("UpDown");
    let updown = UpDown::new();
    layout.set_control(0, 0, label);
    layout.set_control(1, 0, updown);
    layout.set_horizontal_expand(&[0], &[1.0]);
    layout
}

fn left_grid_layout() -> Layout {
    let layout = Layout::new(2, 4);
    let updown_layout = updown_layout();
    let label = Label::new();
    label.set_text("Hello!, I'm a label.");
    let button1 = Button::new();
    button1.set_text("Push Button");
    let button2 = Button::new();
    button2.set_text("Check Button");
    let slider = Slider::new();
    let popup = PopUp::new();
    let edit = Edit::new();
    let progress = Progress::new();
    popup.add_element("Option 1", None);
    popup.add_element("Option 2", None);
    popup.add_element("Option 3", None);
    popup.add_element("Option 4", None);
    progress.set_undefined(true);
    layout.set_control(0, 0, label);
    layout.set_control(0, 1, button1);
    layout.set_control(0, 2, button2);
    layout.set_control(0, 3, slider);
    layout.set_control(1, 0, popup);
    layout.set_control(1, 1, edit);
    layout.set_control(1, 2, updown_layout);
    layout.set_control(1, 3, progress);
    layout.set_horizontal_size(0, 150.0);
    layout.set_horizontal_size(1, 150.0);
    layout.set_horizontal_margin(0, 5.0);
    layout.set_vertical_margin(0, 5.0);
    layout.set_vertical_margin(2, 5.0);
    layout.set_vertical_margin(1, 5.0);
    layout
}

fn left_layout() -> Layout {
    let layout = Layout::new(1, 2);
    let left_grid_layout = left_grid_layout();
    let button = Button::new();
    button.set_text("Clear");
    layout.set_control(0, 0, left_grid_layout);
    layout.set_control(0, 1, button);
    layout.set_vertical_margin(0, 5.0);
    layout
}

fn top_layout() -> Layout {
    let layout = Layout::new(2, 1);
    let left_layout = left_layout();
    let view = TextView::new();
    layout.set_control(0, 0, left_layout);
    layout.set_control(1, 0, view);
    layout.set_horizontal_size(1, 230.0);
    layout.set_horizontal_margin(0, 5.0);
    layout
}

fn bottom_layout() -> Layout {
    let layout = Layout::new(6, 1);
    let label1 = Label::new();
    label1.set_text("Select 1");
    let label2 = Label::new();
    label2.set_text("Select 2");
    let label3 = Label::new();
    label3.set_text("Select 3");
    let label4 = Label::new();
    label4.set_text("Select 4");
    let label5 = Label::new();
    label5.set_text("Select 5");
    let label6 = Label::new();
    label6.set_text("Select 6");
    label1.set_style_over(FontStyle::Underlined);
    label2.set_style_over(FontStyle::Underlined);
    label3.set_style_over(FontStyle::Underlined);
    label4.set_style_over(FontStyle::Underlined);
    label5.set_style_over(FontStyle::Underlined);
    label6.set_style_over(FontStyle::Underlined);
    layout.set_control(0, 0, label1);
    layout.set_control(1, 0, label2);
    layout.set_control(2, 0, label3);
    layout.set_control(3, 0, label4);
    layout.set_control(4, 0, label5);
    layout.set_control(5, 0, label6);
    layout
}

fn main_layout() -> Layout {
    let layout = Layout::new(1, 2);
    let layout1 = top_layout();
    let layout2 = bottom_layout();
    layout.set_control(0, 0, layout1);
    layout.set_control(0, 1, layout2);
    layout.set_margin(5.0, 5.0, 5.0, 5.0);
    layout.set_vertical_margin(0, 5.0);
    layout
}

pub fn sublayouts() -> Panel {
    let panel = Panel::new();
    let layout = main_layout();
    panel.add_layout(layout);
    panel
}
