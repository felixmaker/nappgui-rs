use nappgui::prelude::*;

pub fn sliders() -> Panel {
    let panel = Panel::new();

    let layout1 = Layout::new(2, 1);
    let layout2 = Layout::new(1, 8);

    let label1 = Label::new();
    label1.set_text("Slider");
    let label2 = Label::new();
    label2.set_text("Slider  (discrete 6 steps)");
    let label3 = Label::new();
    label3.set_text("Progress Bar");
    let label4 = Label::new();
    label4.set_text("Progress Undefined");

    let progress1 = Progress::new();
    let progress2 = Progress::new();

    let slider1 = Slider::new();
    let slider2 = Slider::new();
    let slider3 = Slider::new_vertical();

    slider2.set_steps(6);
    slider1.set_on_moved_handler(move |params| {
        progress1.set_value(params.position);
    });

    progress2.set_undefined(true);

    slider1.set_tooltip("Horizontal Slider");
    slider2.set_tooltip("Horizontal Discrete Slider");
    slider3.set_tooltip("Vertical Slider");

    layout2.set_control(0, 0, label1);
    layout2.set_control(0, 2, label2);
    layout2.set_control(0, 4, label3);
    layout2.set_control(0, 6, label4);

    layout2.set_control(0, 1, slider1);
    layout2.set_control(0, 3, slider2);

    layout1.set_control(1, 0, slider3);
    layout2.set_control(0, 5, progress1);
    layout2.set_control(0, 7, progress2);

    layout2.set_horizontal_size(0, 300.0);
    layout1.set_control(0, 0, layout2);
    layout2.set_vertical_margin(0, 5.0);
    layout2.set_vertical_margin(1, 5.0);
    layout2.set_vertical_margin(2, 5.0);
    layout2.set_vertical_margin(3, 5.0);
    layout2.set_vertical_margin(4, 5.0);
    layout2.set_vertical_margin(5, 5.0);
    layout2.set_vertical_margin(6, 5.0);
    layout2.set_horizontal_margin(0, 10.0);

    panel.add_layout(layout1);

    panel
}
