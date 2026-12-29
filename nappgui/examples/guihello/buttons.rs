use nappgui::prelude::*;

use crate::res::*;

fn flatbuttons() -> Layout {
    let layout = Layout::new(6, 1);
    let button1 = Button::new_flat();
    button1.set_text("Open File");
    button1.set_image(gui_image(FOLDER24_PNG));
    let button2 = Button::new_flat();
    button2.set_text("Save File");
    button2.set_image(gui_image(DISK24_PNG));
    let button3 = Button::new_flat();
    button3.set_text("Search File");
    button3.set_image(gui_image(SEARCH24_PNG));
    let button4 = Button::new_flat();
    button4.set_text("Edit File");
    button4.set_image(gui_image(EDIT24_PNG));
    let button5 = Button::new_flat();
    button5.set_text("Add File");
    button5.set_image(gui_image(PLUS24_PNG));
    let button6 = Button::new_flat();
    button6.set_text("Delete File");
    button6.set_image(gui_image(ERROR24_PNG));

    layout.set_control(0, 0, button1);
    layout.set_control(1, 0, button2);
    layout.set_control(2, 0, button3);
    layout.set_control(3, 0, button4);
    layout.set_control(4, 0, button5);
    layout.set_control(5, 0, button6);

    layout
}

fn radios() -> Layout {
    let layout = Layout::new(1, 4);

    let radio1 = Button::new();
    radio1.set_text("&Wireframe");
    let radio2 = Button::new();
    radio2.set_text("&Shaded");
    let radio3 = Button::new();
    radio3.set_text("&Realistic");
    let radio4 = Button::new();
    radio4.set_text("&V-Ray");

    radio1.set_state(GuiState::On);

    layout.set_control(0, 0, radio1);
    layout.set_control(0, 1, radio2);
    layout.set_control(0, 2, radio3);
    layout.set_control(0, 3, radio4);

    layout.set_margin(5f32, 5f32, 5f32, 5f32);
    layout.set_vertical_margin(0, 3f32);
    layout.set_vertical_margin(1, 3f32);
    layout.set_vertical_margin(2, 3f32);

    layout
}

fn checks() -> Layout {
    let layout = Layout::new(1, 4);

    let check1 = Button::new();
    check1.set_text("&Lines");
    let check2 = Button::new();
    check2.set_text("M&eshes");
    let check3 = Button::new();
    check3.set_text("M&aterials");
    let check4 = Button::new();
    check4.set_text("L&ights");

    check1.set_state(GuiState::On);
    check2.set_state(GuiState::Off);
    check3.set_state(GuiState::Off);
    check4.set_state(GuiState::On);

    layout.set_control(0, 0, check1);
    layout.set_control(0, 1, check2);
    layout.set_control(0, 2, check3);
    layout.set_control(0, 3, check4);

    layout.set_margin(5f32, 5f32, 5f32, 5f32);
    layout.set_vertical_margin(0, 3f32);
    layout.set_vertical_margin(1, 3f32);
    layout.set_vertical_margin(2, 3f32);
    layout
}

fn pushes(defbutton: &mut Option<Button>) -> Layout {
    let layout = Layout::new(4, 1);
    let push1 = Button::new();
    push1.set_text("Re&try");
    let push2 = Button::new();
    push2.set_text("&Cancel");
    let push3 = Button::new();
    push3.set_text("&Ok");

    push1.set_image(gui_image(RETRY_PNG));

    layout.set_control(0, 0, push1);
    layout.set_control(2, 0, push2);
    layout.set_control(3, 0, push3);

    layout.set_horizontal_margin(2, 5f32);
    layout.set_horizontal_expand(&[1], &[1.0]);

    defbutton.replace(push1);

    layout
}

fn buttons(defbutton: &mut Option<Button>) -> Layout {
    let layout = Layout::new(1, 3);
    let layout1 = flatbuttons();
    let layout2 = Layout::new(2, 2);
    let layout3 = radios();
    let layout4 = checks();
    let layout5 = pushes(defbutton);

    let check1 = Button::new();
    check1.set_text("Enable 3&D Render");
    let check2 = Button::new();
    check2.set_text("Enable &Preview Settings");

    check1.set_state(GuiState::On);
    check2.set_state(GuiState::Mixed);

    layout.set_control(0, 0, layout1);

    layout2.set_control(0, 0, check1);
    layout2.set_control(0, 1, layout3);
    layout2.set_control(1, 0, check2);
    layout2.set_control(1, 1, layout4);

    layout.set_control(0, 1, layout2);
    layout.set_control(0, 2, layout5);

    layout.set_horizontal_align(0, 0, Align::Left);
    layout2.set_margin(5f32, 5f32, 5f32, 5f32);
    layout2.set_horizontal_margin(0, 10f32);
    layout5.set_margin(5f32, 5f32, 5f32, 5f32);

    layout
}

pub fn buttons_basics(defbutton: &mut Option<Button>) -> Panel {
    let layout = buttons(defbutton);
    let panel = Panel::new();
    panel.add_layout(layout);
    panel
}
