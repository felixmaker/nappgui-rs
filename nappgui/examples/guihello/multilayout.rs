use nappgui::prelude::*;

fn multilayout_panel() -> Panel {
    let panel = Panel::new();
    let layout1 = Layout::new(2, 5);
    let layout2 = Layout::new(1, 10);
    let label1 = Label::new();
    label1.set_text("User Name:");
    let label2 = Label::new();
    label2.set_text("Password:");
    let label3 = Label::new();
    label3.set_text("Address:");
    let label4 = Label::new();
    label4.set_text("City:");
    let label5 = Label::new();
    label5.set_text("Phone:");
    let edit1 = Edit::new();
    let edit2 = Edit::new();
    let edit3 = Edit::new();
    let edit4 = Edit::new();
    let edit5 = Edit::new();

    edit1.set_text("Amanda Callister");
    edit2.set_text("aQwe56nhjJk");
    edit3.set_text("35, Tuam Road");
    edit4.set_text("Galway - Ireland");
    edit5.set_text("+35 654 333 000");
    edit2.set_passmode(true);

    layout1.set_control(0, 0, label1);
    layout1.set_control(0, 1, label2);
    layout1.set_control(0, 2, label3);
    layout1.set_control(0, 3, label4);
    layout1.set_control(0, 4, label5);

    layout1.set_control(1, 0, edit1);
    layout1.set_control(1, 1, edit2);
    layout1.set_control(1, 2, edit3);
    layout1.set_control(1, 3, edit4);
    layout1.set_control(1, 4, edit5);

    layout1.set_horizontal_size(1, 300.0);
    layout1.set_horizontal_margin(0, 5.0);
    layout1.set_vertical_margin(0, 5.0);
    layout1.set_vertical_margin(1, 5.0);
    layout1.set_vertical_margin(2, 5.0);
    layout1.set_vertical_margin(3, 5.0);

    layout2.set_control(0, 0, label1);
    layout2.set_control(0, 2, label2);
    layout2.set_control(0, 4, label3);
    layout2.set_control(0, 6, label4);
    layout2.set_control(0, 8, label5);
    layout2.set_control(0, 1, edit1);
    layout2.set_control(0, 3, edit2);
    layout2.set_control(0, 5, edit3);
    layout2.set_control(0, 7, edit4);
    layout2.set_control(0, 9, edit5);
    layout2.set_horizontal_size(0, 200.0);
    layout2.set_vertical_margin(1, 5.0);
    layout2.set_vertical_margin(3, 5.0);
    layout2.set_vertical_margin(5, 5.0);
    layout2.set_vertical_margin(7, 5.0);

    panel.add_layout(layout1);
    panel.add_layout(layout2);
    panel
}

pub fn multilayouts() -> Panel {
    let panel1 = Panel::new();
    let panel2 = multilayout_panel();
    let button1 = Button::new();
    button1.set_text("Layout 1");
    button1.set_state(GuiState::On);
    let button2 = Button::new();
    button2.set_text("Layout 2");
    let layout1 = Layout::new(1, 2);
    let layout2 = Layout::new(2, 1);

    let panel = panel2;
    button1.set_on_click_handler(move |params| {
        panel.set_visible_layout(params.index);
        panel.update();
    });

    layout2.set_control(0, 0, button1);
    layout2.set_control(1, 0, button2);
    layout1.set_control(0, 0, layout2);
    layout1.set_control(0, 1, panel2);

    layout1.set_vertical_margin(0, 10.0);
    layout2.set_horizontal_margin(0, 10.0);
    layout1.set_horizontal_align(0, 0, Align::Left);

    panel1.add_layout(layout1);
    panel1
}