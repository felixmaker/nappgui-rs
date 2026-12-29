use std::cell::RefCell;
use std::rc::Rc;

use nappgui::prelude::*;

#[derive(Default)]
struct Data {
    type_: u32,
    label: Option<Label>,
    window: Option<Window>,
}

fn window_title(type_: u32) -> String {
    match type_ {
        0 => "Modal Window without [Return] nor [Esc]".to_string(),
        1 => "Modal Window with [Return]".to_string(),
        2 => "Modal Window with [Esc]".to_string(),
        3 => "Modal Window with [Return] and [Esc]".to_string(),
        _ => "".to_string(),
    }
}

fn window_flags(type_: u32) -> WindowFlags {
    let mut flags = WindowFlags::Title | WindowFlags::Close;
    match type_ {
        1 => flags |= WindowFlags::Return,
        2 => flags |= WindowFlags::Escape,
        3 => flags |= WindowFlags::Return | WindowFlags::Escape,
        _ => {}
    }
    flags
}

fn close_layout(window: &Window) -> Layout {
    let layout = Layout::new(1, 4);
    let button1 = Button::new();
    button1.set_text("Close modal with 10 value");
    let button2 = Button::new();
    button2.set_text("Close modal with 20 value");
    let button3 = Button::new();
    button3.set_text("Close modal with 30 value");
    let button4 = Button::new();
    button4.set_text("Close modal with 40 value");

    let window1 = *window;
    button1.set_on_click_handler(move |_| {
        window1.stop_modal(10u32);
    });

    let window2 = *window;
    button2.set_on_click_handler(move |_| {
        window2.stop_modal(20u32);
    });

    let window3 = *window;
    button3.set_on_click_handler(move |_| {
        window3.stop_modal(30u32);
    });

    let window4 = *window;
    button4.set_on_click_handler(move |_| {
        window4.stop_modal(40u32);
    });

    layout.set_control(0, 0, button1);
    layout.set_control(0, 1, button2);
    layout.set_control(0, 2, button3);
    layout.set_control(0, 3, button4);

    layout.set_vertical_margin(0, 5.0);
    layout.set_vertical_margin(1, 5.0);
    layout.set_vertical_margin(2, 5.0);

    layout
}

fn modal_window(data: &Rc<RefCell<Data>>) {
    if let Data {
        type_,
        label: Some(label),
        window: Some(parent),
    } = &*data.borrow()
    {
        let pos = parent.origin();
        let window = Window::new_with_flags(window_flags(*type_));
        let panel = Panel::new();
        let layout1 = Layout::new(2, 1);
        let data = Rc::new(RefCell::new(Data::default()));
        let layout2 = modal_layout(&data);
        let layout3 = close_layout(&window);
        layout1.set_control(0, 0, layout2);
        layout1.set_control(1, 0, layout3);
        layout1.set_horizontal_margin(0, 10.0);
        layout1.set_vertical_align(1, 0, Align::Left);
        layout1.set_margin(10.0, 10.0, 10.0, 10.0);
        panel.add_layout(layout1);
        window.set_panel(panel);
        window.set_title(&window_title(*type_));
        window.set_origin(pos.x + 20.0, pos.y + 20.0);
        let result = window.modal(*parent);
        let text = match GuiClose::try_from(result as i32).ok() {
            Some(GuiClose::Cancel) => format!("Modal stop: [Esc] ({})", result),
            Some(GuiClose::Accept) => format!("Modal stop: [Return] ({})", result),
            Some(GuiClose::Close) => format!("Modal stop: [X] ({})", result),
            _ => format!("Modal stop: {}", result),
        };
        label.set_text(&text);
    }
}

fn modal_layout(data: &Rc<RefCell<Data>>) -> Layout {
    let layout = Layout::new(1, 5);
    let button1 = Button::new();
    button1.set_text("Modal Window without [Return] nor [Esc]");
    let button2 = Button::new();
    button2.set_text("Modal Window with [Return]");
    let button3 = Button::new();
    button3.set_text("Modal Window with [Esc]");
    let button4 = Button::new();
    button4.set_text("Modal Window with [Return] and [Esc]");
    let label = Label::new();
    label.set_text("Modal stop: --");

    let data1 = data.clone();
    button1.set_on_click_handler(move |_| {
        modal_window(&data1);
    });

    layout.set_control(0, 0, button1);
    layout.set_control(0, 1, button2);
    layout.set_control(0, 2, button3);
    layout.set_control(0, 3, button4);
    layout.set_control(0, 4, label);
    layout.set_horizontal_align(0, 4, Align::Justify); // make label shown full.

    layout.set_vertical_margin(0, 5.0);
    layout.set_vertical_margin(1, 5.0);
    layout.set_vertical_margin(2, 5.0);
    layout.set_vertical_margin(3, 20.0);

    data.borrow_mut().label = Some(label);

    layout
}

pub fn modal_windows(parent: Window) -> Panel {
    let data = Rc::new(RefCell::new(Data {
        window: Some(parent),
        ..Default::default()
    }));
    let panel = Panel::new();
    let layout = modal_layout(&data);

    panel.add_layout(layout);
    panel
}
