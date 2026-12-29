use std::{cell::RefCell, rc::Rc};

use nappgui::prelude::*;

#[derive(Default)]
struct Data {
    parent: Option<Window>,
    flywin: Option<Window>,
    text: Option<TextView>,
    edit: Option<Edit>,
    align: u32,
}

fn align_layout(data: &Rc<RefCell<Data>>) -> Layout {
    let layout = Layout::new(4, 1);
    let button1 = Button::new();
    button1.set_text("Left-top");
    let button2 = Button::new();
    button2.set_text("Left-bottom");
    let button3 = Button::new();
    button3.set_text("Right-top");
    let button4 = Button::new();
    button4.set_text("Right-bottom");

    let data = data.clone();
    button1.set_on_click_handler(move |params| {
        data.borrow_mut().align = params.index;
    });
    layout.set_control(0, 0, button1);
    layout.set_control(1, 0, button2);
    layout.set_control(2, 0, button3);
    layout.set_control(3, 0, button4);
    layout.set_horizontal_margin(0, 5.0);
    layout.set_horizontal_margin(1, 5.0);
    layout.set_horizontal_margin(2, 5.0);
    button1.set_state(GuiState::On);
    layout
}

fn controls_layout(data: &Rc<RefCell<Data>>) -> Layout {
    let layout = Layout::new(5, 1);
    let button1 = Button::new();
    button1.set_text("Push Button");
    let button2 = Button::new();
    button2.set_text("...");
    let data1 = data.clone();
    button2.set_on_click_handler(move |_| {
        if let Data {
            parent: Some(parent),
            edit: Some(edit),
            flywin: Some(flywin),
            align,
            ..
        } = &*data1.borrow()
        {
            let parent = parent;
            let frame = parent.control_frame(*edit);
            let mut pos = parent.client_to_screen(frame.position.x, frame.position.y);
            let size = flywin.size();

            match *align {
                0 => pos.y += frame.size.height,
                1 => pos.y -= size.height,
                2 => {
                    pos.x -= size.width - frame.size.width;
                    pos.y += frame.size.height;
                }
                3 => {
                    pos.x -= size.width - frame.size.width;
                    pos.y -= size.height;
                }
                _ => {}
            }

            flywin.set_origin(pos.x, pos.y);
            flywin.overlay(*parent);
        }
    });
    let slider = Slider::new();
    let edit = Edit::new();
    layout.set_control(0, 0, button1);
    layout.set_control(1, 0, slider);
    layout.set_control(3, 0, edit);
    layout.set_control(4, 0, button2);
    layout.set_horizontal_margin(0, 5.0);
    layout.set_horizontal_margin(1, 5.0);
    layout.set_horizontal_expand(&[2], &[1.0]);
    data.borrow_mut().edit = Some(edit);
    layout
}

fn listbox_layout(data: &Rc<RefCell<Data>>) -> Layout {
    let layout = Layout::new(2, 1);
    let list = ListBox::new();
    let text = TextView::new();
    list.add_element("Item 1", None);
    list.add_element("Item 2", None);
    list.add_element("Item 3", None);
    list.add_element("Item 4", None);
    let data1 = data.clone();
    list.set_on_down_handler(move |params| {
        if params.button == GuiMouse::Right && params.tag != u32::MAX {
            let menu = Menu::new();
            for i in 0..4 {
                let item = MenuItem::new();
                item.set_text(&format!("Item {} Option {}", params.tag + 1, i + 1));
                item.on_click(|_| {});
                menu.add_item(item);
            }

            let pos = gui_mouse_postion();
            if let Data {
                parent: Some(window),
                ..
            } = &*data1.borrow()
            {
                let window = window;
                menu.launch(window, pos.x, pos.y);
            }
        }
        true
    });
    layout.set_control(0, 0, list);
    layout.set_control(1, 0, text);
    layout.set_horizontal_margin(0, 20.0);
    data.borrow_mut().text = Some(text);
    layout
}

fn layout(data: &Rc<RefCell<Data>>) -> Layout {
    let layout = Layout::new(1, 5);
    let layout2 = align_layout(data);
    let layout3 = controls_layout(data);
    let layout4 = listbox_layout(data);
    let label1 = Label::new();
    label1.set_text("A flyout window will be show when you press ... button\nPress [ESC] or [RETURN] to close the flyout window");
    let label2 = Label::new();
    label2.set_text("A popup menu will be show when right click in ListBox");
    layout.set_control(0, 0, label1);
    layout.set_control(0, 1, layout2);
    layout.set_control(0, 2, layout3);
    layout.set_control(0, 3, label2);
    layout.set_control(0, 4, layout4);
    layout.set_vertical_margin(0, 10.0);
    layout.set_vertical_margin(1, 5.0);
    layout.set_vertical_margin(2, 5.0);
    layout.set_vertical_margin(3, 5.0);
    label1.set_multiline(true);
    layout
}

fn create_flywin() -> Window {
    let nrows = 4;
    let layout = Layout::new(2, nrows);
    let panel = Panel::new();
    let window = Window::new_with_flags(WindowFlags::Return | WindowFlags::Escape);

    for i in 0..nrows {
        let label = Label::new();
        label.set_text(&format!("Flyout control {}", i));
        let slider = Slider::new();
        layout.set_control(0, i, label);
        layout.set_control(1, i, slider);

        if i < nrows - 1 {
            layout.set_vertical_margin(i, 5.0);
        }
    }

    layout.set_horizontal_margin(0, 5.0);
    layout.set_margin(10.0, 10.0, 10.0, 10.0);
    layout.set_border_color(Color::red(204));
    panel.add_layout(layout);
    window.set_panel(panel);
    window
}

pub fn flyout_window(window: Window) -> Panel {
    let data = Data {
        parent: Some(window),
        flywin: Some(create_flywin()),
        ..Default::default()
    };
    let data = Rc::new(RefCell::new(data));
    let panel = Panel::new();
    let layout = layout(&data);
    panel.add_layout(layout);
    panel
}
