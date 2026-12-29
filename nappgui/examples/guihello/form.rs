use std::{cell::RefCell, rc::Rc};

use nappgui::{
    gui::event::{ButtonEvent, TextEvent, TextFilterEvent},
    prelude::*,
};

struct FormData {
    window: Window,
    validate_check: Option<Button>,
}

fn modal_window(edit: &Edit, text: &str, focus_info: &FocusInfo) -> Window {
    let message = format!("Do you want to validate the text '{}' of the EditBox '{:?}'? The focus will be moved to the 'todo!' control using the '{:?}' action.", text, edit, focus_info.action);

    let window = Window::new_with_flags(WindowFlags::Escape);

    let panel = Panel::new();

    let layout1 = Layout::new(1, 2);
    let layout2 = Layout::new(3, 1);

    let label = Label::new();
    label.set_text(&message);
    label.set_multiline(true);

    let button1 = Button::new();
    button1.set_text("Yes");
    let button2 = Button::new();
    button2.set_text("No");

    let window1 = window;
    button1.set_on_click_handler(move |_| {
        window1.stop_modal(GuiClose::Accept as u32);
    });

    let window2 = window;
    button2.set_on_click_handler(move |_| {
        window2.stop_modal(GuiClose::Cancel as u32);
    });

    layout1.set_control(0, 0, label);
    layout2.set_control(1, 0, button1);
    layout2.set_control(2, 0, button2);
    layout1.set_control(0, 1, layout2);

    layout1.set_horizontal_size(0, 250.0);
    layout1.set_vertical_margin(0, 10.0);
    layout2.set_horizontal_margin(1, 5.0);
    layout2.set_margin(0.0, 10.0, 0.0, 0.0);
    layout1.set_margin(10.0, 10.0, 10.0, 10.0);
    layout2.set_horizontal_expand(&[0], &[1.0]);

    window.set_title("Data validation");
    panel.add_layout(layout1);
    window.set_panel(panel);
    window.set_default_button(button1);

    window
}

fn modal_pos(window: &Window, parent: &Window) -> Point2D {
    let pos = parent.origin();
    let s1 = parent.size();
    let s2 = window.size();
    let x = pos.x + (s1.width - s2.width) / 2.0;
    let y = pos.y + (s1.height - s2.height) / 2.0;
    Point2D { x, y }
}

fn validate_field(data: Rc<RefCell<FormData>>, edit: &Edit, text: &str) -> bool {
    let window = &data.borrow().window;

    let focus_info = window.focus_info();
    let modal = modal_window(edit, text, &focus_info);

    let pos = modal_pos(&modal, window);
    modal.set_origin(pos.x, pos.y);
    matches!(
        GuiClose::try_from(modal.modal(*window) as i32).ok(),
        Some(GuiClose::Accept)
    )
}

fn numbers(data: Rc<RefCell<FormData>>, color_bg: Color) -> Layout {
    let layout = Layout::new(5, 1);
    let label = Label::new();
    label.set_text("Height (cm):");
    let edit1 = Edit::new();
    let edit2 = Edit::new();
    let updown1 = UpDown::new();
    let updown2 = UpDown::new();

    edit1.set_text("25");
    edit2.set_text("175");
    edit1.set_autoselect(true);
    edit1.set_align(Align::Right);
    edit2.set_align(Align::Right);

    edit1.set_on_filter_handler(|params| -> TextFilterEvent { filter_number(params) });
    edit2.set_on_filter_handler(|params| -> TextFilterEvent { filter_number(params) });

    let data1 = data.clone();
    let edit01 = edit1.clone();
    edit1.set_on_change_handler(move |params| -> bool { on_edit_change(data1.clone(), &edit01, params) });
    let data2 = data.clone();
    let edit01 = edit2.clone();
    edit2.set_on_change_handler(move |params| -> bool { on_edit_change(data2.clone(), &edit01, params) });

    edit1.set_background_color_focus(color_bg);
    edit2.set_background_color_focus(color_bg);

    let edit_1 = edit1.clone();
    updown1.set_on_click_handler(move |params| {
        on_updown_click(&edit_1, params);
    });

    let edit_2 = edit2.clone();
    updown2.set_on_click_handler(move |params| {
        on_updown_click(&edit_2, params);
    });

    updown1.set_tooltip("Increase/Decrease age");
    updown2.set_tooltip("Increase/Decrease height");

    layout.set_control(2, 0, label);
    layout.set_control(0, 0, edit1);
    layout.set_control(3, 0, edit2);
    layout.set_control(1, 0, updown1);
    layout.set_control(4, 0, updown2);

    layout.set_horizontal_margin(1, 10.);
    layout.set_horizontal_margin(2, 10.);
    layout.set_horizontal_expand(&[0, 3], &[0.5, 0.5]);

    layout
}

fn on_updown_click(edit: &Edit, params: &ButtonEvent) {
    let text = edit.text();
    let mut n: i32 = text.parse().unwrap();
    if params.index == 0 {
        n = n + 1;
    } else {
        n = n - 1
    }
    edit.set_text(n.to_string().as_str());
}

fn on_edit_change(data: Rc<RefCell<FormData>>, edit: &Edit, params: &TextEvent) -> bool {
    let data_cloned = data.clone();
    if let Some(button) = &data.borrow().validate_check {
        if button.state() == GuiState::On {
            return validate_field(data_cloned, edit, &params.text);
        }
    };
    false
}

fn only_number(text: &str) -> String {
    let mut vec = Vec::new();
    for char in text.as_bytes() {
        if char.is_ascii_digit() {
            vec.push(*char);
        } else {
            break;
        }
    }
    String::from_utf8(vec).unwrap()
}

fn filter_number(params: &TextEvent) -> TextFilterEvent {
    let text = only_number(&params.text);
    TextFilterEvent {
        apply: true,
        text,
        current_position: 0,
    }
}

fn edits(data: Rc<RefCell<FormData>>) -> Layout {
    let colorbg = Color::rgb(112, 112, 48);

    let layout1 = Layout::new(2, 6);
    let layout2 = numbers(data.clone(), colorbg);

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
    let label6 = Label::new();
    label6.set_text("Age:");

    label1.set_color_over(Color::rgb(255, 128, 52));
    label2.set_color_over(Color::rgb(70, 129, 207));
    label3.set_color_over(Color::rgb(119, 188, 31));
    label4.set_style_over(FontStyle::Italic | FontStyle::Underlined);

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

    edit1.set_select(2, 6);
    edit2.set_passmode(true);

    let data1 = data.clone();
    let edit01 = edit1.clone();
    edit1.set_on_change_handler(move |params| on_edit_change(data1.clone(), &edit01, params));
    let data2 = data.clone();
    let edit01 = edit2.clone();
    edit2.set_on_change_handler(move |params| on_edit_change(data2.clone(), &edit01, params));
    let data3 = data.clone();
    let edit01 = edit2.clone();
    edit3.set_on_change_handler(move |params| on_edit_change(data3.clone(), &edit01, params));
    let data4 = data.clone();
    let edit01 = edit2.clone();
    edit4.set_on_change_handler(move |params| on_edit_change(data4.clone(), &edit01, params));
    let data5 = data.clone();
    let edit01 = edit2.clone();
    edit5.set_on_change_handler(move |params| on_edit_change(data5.clone(), &edit01, params));

    edit1.set_background_color_focus(colorbg);
    edit2.set_background_color_focus(colorbg);
    edit3.set_background_color_focus(colorbg);
    edit4.set_background_color_focus(colorbg);
    edit5.set_background_color_focus(colorbg);

    layout1.set_control(0, 0, label1);
    layout1.set_control(0, 1, label2);
    layout1.set_control(0, 2, label3);
    layout1.set_control(0, 3, label4);
    layout1.set_control(0, 4, label5);
    layout1.set_control(0, 5, label6);

    layout1.set_control(1, 0, edit1);
    layout1.set_control(1, 1, edit2);
    layout1.set_control(1, 2, edit3);
    layout1.set_control(1, 3, edit4);
    layout1.set_control(1, 4, edit5);

    layout1.set_control(1, 5, layout2);

    layout1.set_horizontal_margin(0, 5.);
    layout1.set_horizontal_expand(&[1], &[1.0]);
    layout1.set_vertical_margin(0, 5.);
    layout1.set_vertical_margin(1, 5.);
    layout1.set_vertical_margin(2, 5.);
    layout1.set_vertical_margin(3, 5.);
    layout1.set_vertical_margin(4, 5.);

    layout1
}

fn toolbar(data: Rc<RefCell<FormData>>) -> Layout {
    let layout = Layout::new(1, 1);
    let button = Button::new();
    button.set_text("Field validations");
    layout.set_control(0, 0, button);
    let mut data = data.borrow_mut();
    data.validate_check = Some(button);
    layout
}

fn form(data: Rc<RefCell<FormData>>) -> Layout {
    let layout1 = Layout::new(1, 3);
    let data2 = data.clone();
    let data3 = data.clone();
    let layout2 = edits(data2);
    let layout3 = toolbar(data3);
    let label = Label::new();
    label.set_text("Please fill in all the information on the form. We will use this data to send commercial mail at all hours, not caring much if it bothers you or not.");
    label.set_style_over(FontStyle::Italic);
    label.set_multiline(true);

    layout1.set_control(0, 0, layout2);
    layout1.set_control(0, 1, layout3);
    layout1.set_control(0, 2, label);

    layout1.set_horizontal_size(0, 300.);
    layout1.set_horizontal_align(0, 1, Align::Left);
    layout1.set_vertical_margin(0, 10.);
    layout1.set_vertical_margin(1, 10.);
    layout1.set_margin(10., 10., 10., 10.);
    layout1.set_tabstop(0, 1, false);

    layout1
}

pub fn form_basic(window: Window) -> Panel {
    let data = Rc::new(RefCell::new(FormData {
        window: window,
        validate_check: None,
    }));

    let layout = form(data);
    let panel = Panel::new();
    panel.add_layout(layout);
    panel
}
