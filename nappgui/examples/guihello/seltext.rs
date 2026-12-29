use std::{cell::RefCell, rc::Rc};

use crate::res::*;
use nappgui::prelude::*;

#[derive(Default, Debug)]
struct SelData {
    window: Option<Window>,
    edit_range: Option<Edit>,
    caps: Option<Button>,
    text: Option<TextView>,
    info_text: Option<TextView>,
}

fn text_controls(data: Rc<RefCell<SelData>>) -> Layout {
    let layout = Layout::new(7, 1);
    let button1 = Button::new_flat();
    button1.set_text("Copy");
    button1.set_image(gui_image(COPY_PNG));
    let button2 = Button::new_flat();
    button2.set_text("Paste");
    button2.set_image(gui_image(PASTE_PNG));
    let button3 = Button::new_flat();
    button3.set_text("Cut");
    button3.set_image(gui_image(CUT_PNG));
    let button4 = Button::new();
    button4.set_text("Select Text");
    let button5 = Button::new();
    button5.set_text("Caps");
    let button6 = Button::new();
    button6.set_text("Wrap");
    let edit = Edit::new();
    edit.set_text("2,6");

    let data1 = data.clone();
    button1.set_on_click_handler(move |_| {
        if let Some(window) = &data1.borrow().window {
            let window = window;
            if let Some(control) = window.focus() {
                if let Some(edit) = control.as_edit() {
                    edit.copy();
                } else if let Some(textview) = control.as_textview() {
                    textview.copy();
                }
            }
        }
    });

    let data2 = data.clone();
    button2.set_on_click_handler(move |_| {
        if let Some(window) = &data2.borrow().window {
            let window = window;
            if let Some(control) = window.focus() {
                if let Some(edit) = control.as_edit() {
                    edit.paste();
                } else if let Some(textview) = control.as_textview() {
                    textview.paste();
                }
            }
        }
    });

    let data3 = data.clone();
    button3.set_on_click_handler(move |_| {
        if let Some(window) = &data3.borrow().window {
            let window = window;
            if let Some(control) = window.focus() {
                if let Some(edit) = control.as_edit() {
                    edit.cut();
                } else if let Some(textview) = control.as_textview() {
                    textview.cut();
                }
            }
        }
    });

    let data4 = data.clone();
    button4.set_on_click_handler(move |_| {
        let data = data4.borrow();
        if let Some(window) = &data.window {
            let window = window;
            if let Some(range) = &data.edit_range {
                let text = range.text();
                let group: Vec<usize> = text
                    .trim()
                    .split(",")
                    .map(|x| x.parse::<usize>().unwrap_or(0))
                    .collect();
                let left = *group.get(0).unwrap_or(&0);
                let right = *group.get(1).unwrap_or(&1);

                if let Some(control) = window.focus() {
                    if let Some(edit) = control.as_edit() {
                        edit.set_select(left as _, right as _);
                    } else if let Some(textview) = control.as_textview() {
                        textview.set_select(left as _, right as _);
                    }
                }
            }
        }
    });

    let data6 = data.clone();
    button6.set_on_click_handler(move |params| {
        if let Some(text) = &data6.borrow().text {
            text.wrap(if params.state == GuiState::On {
                true
            } else {
                false
            });
        }
    });

    button6.set_state(GuiState::On);

    layout.set_control(0, 0, button1);
    layout.set_control(1, 0, button2);
    layout.set_control(2, 0, button3);
    layout.set_control(3, 0, edit);
    layout.set_control(4, 0, button4);
    layout.set_control(5, 0, button5);
    layout.set_control(6, 0, button6);

    layout.set_horizontal_size(3, 40.0);
    layout.set_horizontal_margin(0, 5.0);
    layout.set_horizontal_margin(1, 5.0);
    layout.set_horizontal_margin(2, 5.0);
    layout.set_horizontal_margin(3, 5.0);
    layout.set_horizontal_margin(4, 5.0);
    layout.set_horizontal_margin(5, 5.0);

    (*data.borrow_mut()).edit_range = Some(edit);
    (*data.borrow_mut()).caps = Some(button5);

    layout
}

fn textview_controls(data: Rc<RefCell<SelData>>) -> Layout {
    let layout = Layout::new(5, 1);
    let label = Label::new();
    label.set_text("TextView");

    let button1 = Button::new_flat();
    button1.set_text("Edit");
    button1.set_image(gui_image(EDIT16_PNG));
    let button2 = Button::new_flat();
    button2.set_text("Cursor");
    button2.set_image(gui_image(CURSOR16_PNG));
    let button3 = Button::new_flat();
    button3.set_text("Error");
    button3.set_image(gui_image(ERROR16_PNG));

    let data1 = data.clone();
    button1.set_on_click_handler(move |_| {
        if let Some(text) = &data1.borrow().text {
            text.write("add");
        }
    });

    let data2 = data.clone();
    button2.set_on_click_handler(move |_| {
        if let Some(text) = &data2.borrow().text {
            text.write("ins");
        }
    });

    let data3 = data.clone();
    button3.set_on_click_handler(move |_| {
        if let Some(text) = &data3.borrow().text {
            text.delete_select();
        }
    });

    button1.set_tooltip("Add text at the end of TextView");
    button2.set_tooltip("Insert text at cursor position in TextView");
    button3.set_tooltip("Delete the selected text, without copy into clipboard");

    layout.set_control(0, 0, label);
    layout.set_control(2, 0, button1);
    layout.set_control(3, 0, button2);
    layout.set_control(4, 0, button3);

    layout.set_horizontal_expand(&[1], &[1.0]);

    layout
}

fn layout(data: Rc<RefCell<SelData>>) -> Layout {
    let layout1 = Layout::new(1, 11);
    let layout2 = textview_controls(data.clone());
    let layout3 = text_controls(data.clone());

    let label1 = Label::new();
    label1.set_text("EditBox");
    let label2 = Label::new();
    label2.set_text("EditBox (multiline)");
    let label3 = Label::new();
    label3.set_text("EditBox (multiline with user-height)");
    let label5 = Label::new();
    label5.set_text("Info");

    let edit1 = Edit::new();
    let edit2 = Edit::new_multiline();
    let edit3 = Edit::new_multiline();

    edit1.set_text("This is a text in the EditBox control");
    edit2.set_text("This is a text in the multiline EditBox control");
    edit3.set_text("This is a text in the multiline EditBox control");

    let text1 = TextView::new();
    let text2 = TextView::new();

    // todo! edit_min_height
    // todo! callback on edit

    layout1.set_control(0, 0, label1);
    layout1.set_control(0, 1, edit1);
    layout1.set_control(0, 2, label2);
    layout1.set_control(0, 3, edit2);
    layout1.set_control(0, 4, label3);
    layout1.set_control(0, 5, edit3);
    layout1.set_control(0, 6, layout2);
    layout1.set_control(0, 7, text1);
    layout1.set_control(0, 8, layout3);
    layout1.set_control(0, 9, label5);
    layout1.set_control(0, 10, text2);

    layout1.set_tabstop(0, 6, false);
    layout1.set_tabstop(0, 7, true);
    layout1.set_tabstop(0, 8, false);

    layout1.set_horizontal_align(0, 8, Align::Left);
    layout1.set_vertical_margin(1, 5.0);
    layout1.set_vertical_margin(3, 5.0);
    layout1.set_vertical_margin(5, 5.0);
    layout1.set_vertical_margin(7, 5.0);

    (*data.borrow_mut()).text = Some(text1);
    (*data.borrow_mut()).info_text = Some(text2);

    layout1
}

pub fn seltext(window: Window) -> Panel {
    let mut data = SelData::default();
    data.window = Some(window);
    let data = Rc::new(RefCell::new(data));
    let layout = layout(data);
    let panel = Panel::new();
    panel.add_layout(layout);
    panel
}
