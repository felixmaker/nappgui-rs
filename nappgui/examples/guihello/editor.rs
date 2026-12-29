use std::{cell::RefCell, rc::Rc};

use nappgui::prelude::*;

#[derive(Default)]
struct EditData {
    text: Option<TextView>,
    family_popup: Option<PopUp>,
    size_popup: Option<PopUp>,
    color_popup: Option<PopUp>, // todo!
    back_popup: Option<PopUp>, // todo!
    bold_check: Option<Button>,
    italic_check: Option<Button>,
    under_check: Option<Button>,
    strike_check: Option<Button>,
}

fn set_params(data: &Rc<RefCell<EditData>>) {
    let data = data.borrow();

    if let EditData {
        text: Some(text),
        family_popup: Some(family_popup),
        size_popup: Some(size_popup),
        color_popup: Some(_),
        back_popup: Some(_),
        bold_check: Some(bold_check),
        italic_check: Some(italic_check),
        under_check: Some(under_check),
        strike_check: Some(strike_check),
    } = &*data
    {
        let ffamily = family_popup.text(family_popup.selected());
        let size: f32 = size_popup
            .text(size_popup.selected())
            .parse()
            .unwrap();

        let mut fstyle = FontStyle::Normal;
        if bold_check.state() == GuiState::On {
            fstyle |= FontStyle::Bold;
        }
        if italic_check.state() == GuiState::On {
            fstyle |= FontStyle::Italic;
        }
        if strike_check.state() == GuiState::On {
            fstyle |= FontStyle::StrikeOut;
        }
        if under_check.state() == GuiState::On {
            fstyle |= FontStyle::Underlined;
        }

        text.set_font_family(&ffamily);
        text.set_font_size(size);
        text.set_font_style(fstyle);
    }
}

fn font_popup(data: &Rc<RefCell<EditData>>) -> PopUp {
    let popup = PopUp::new();
    for font in Font::installed_families() {
        popup.add_element(&font, None);
    }
    popup.set_list_height(20);

    let data = data.clone();
    popup.set_on_select_handler(move |_| {
        set_params(&data);
    });

    popup
}

fn font_size(data: &Rc<RefCell<EditData>>) -> PopUp {
    let popup = PopUp::new();
    for size in 10..=30 {
        popup.add_element(&size.to_string(), None);
    }

    let data = data.clone();
    popup.set_on_select_handler(move |_| {
        set_params(&data);
    });

    popup
}

fn font_color(data: &Rc<RefCell<EditData>>) -> PopUp {
    let popup = PopUp::new();
    popup.add_element("Default", None);
    popup.add_element("Black", None);
    popup.add_element("White", None);
    popup.add_element("Red", None);
    popup.add_element("Green", None);
    popup.add_element("Blue", None);
    popup.add_element("Yellow", None);
    popup.add_element("Cyan", None);
    popup.add_element("Magenta", None);
    let data = data.clone();
    popup.set_on_select_handler(move |_| {
        set_params(&data);
    });
    popup
}

fn font_style(data: &Rc<RefCell<EditData>>) -> Layout {
    let layout = Layout::new(1, 4);
    let button1 = Button::new();
    button1.set_text("Bold");
    let button2 = Button::new();
    button2.set_text("Italic");
    let button3 = Button::new();
    button3.set_text("Underline");
    let button4 = Button::new();
    button4.set_text("Strikeout");

    layout.set_control(0, 0, button1);
    layout.set_control(0, 1, button2);
    layout.set_control(0, 2, button3);
    layout.set_control(0, 3, button4);

    let data1 = data.clone();
    button1.set_on_click_handler(move |_| {
        set_params(&data1);
    });

    let data2 = data.clone();
    button2.set_on_click_handler(move |_| {
        set_params(&data2);
    });

    let data3 = data.clone();
    button3.set_on_click_handler(move |_| {
        set_params(&data3);
    });

    let data4 = data.clone();
    button4.set_on_click_handler(move |_| {
        set_params(&data4);
    });

    data.borrow_mut().bold_check = Some(button1);
    data.borrow_mut().italic_check = Some(button2);
    data.borrow_mut().under_check = Some(button3);
    data.borrow_mut().strike_check = Some(button4);

    return layout;
}

fn text_controls(data: &Rc<RefCell<EditData>>) -> Layout {
    let layout = Layout::new(5, 2);
    let layout2 = font_style(data);
    let label1 = Label::new();
    label1.set_text("Font family");
    let label2 = Label::new();
    label2.set_text("Font size");
    let label3 = Label::new();
    label3.set_text("Font style");
    let label4 = Label::new();
    label4.set_text("Font color");
    let label5 = Label::new();
    label5.set_text("Back color");
    let popup1 = font_popup(data);
    let popup2 = font_size(data);
    let popup3 = font_color(data);
    let popup4 = font_color(data);
    layout.set_control(0, 0, label1);
    layout.set_control(1, 0, label2);
    layout.set_control(2, 0, label3);
    layout.set_control(3, 0, label4);
    layout.set_control(4, 0, label5);
    layout.set_control(0, 1, popup1);
    layout.set_control(1, 1, popup2);
    layout.set_control(2, 1, layout2);
    layout.set_control(3, 1, popup3);
    layout.set_control(4, 1, popup4);
    layout.set_horizontal_margin(0, 5.0);
    layout.set_horizontal_margin(1, 5.0);
    layout.set_horizontal_margin(2, 5.0);
    layout.set_horizontal_margin(3, 5.0);
    layout.set_vertical_margin(0, 5.0);
    layout.set_vertical_align(0, 1, Align::Left);
    layout.set_vertical_align(1, 1, Align::Left);
    layout.set_vertical_align(2, 1, Align::Left);
    layout.set_vertical_align(3, 1, Align::Left);
    layout.set_vertical_align(4, 1, Align::Left);

    data.borrow_mut().family_popup = Some(popup1);
    data.borrow_mut().size_popup = Some(popup2);
    data.borrow_mut().color_popup = Some(popup3);
    data.borrow_mut().back_popup = Some(popup4);

    layout
}

fn apply_buttons(data: &Rc<RefCell<EditData>>) -> Layout {
    let layout = Layout::new(5, 1);
    let label = Label::new();
    label.set_text("Apply format");
    let button1 = Button::new();
    button1.set_text("Insert text");
    let button2 = Button::new();
    button2.set_text("Add text");
    let button3 = Button::new();
    button3.set_text("All text");
    let button4 = Button::new();
    button4.set_text("Selected text");

    let data1 = data.clone();
    button1.set_on_click_handler(move |_| {
        if let Some(text) = &data1.borrow().text {
            text.current_position_write("ins");
        }
    });

    let data2 = data.clone();
    button2.set_on_click_handler(move |_| {
        if let Some(text) = &data2.borrow().text {
            text.write("add");
        }
    });

    let data3 = data.clone();
    button3.set_on_click_handler(move |_| {
        if let Some(text) = &data3.borrow().text {
            text.apply_all();
        }
    });

    let data4 = data.clone();
    button4.set_on_click_handler(move |_| {
        if let Some(text) = &data4.borrow().text {
            text.apply_select();
        }
    });

    layout.set_control(0, 0, button1);
    layout.set_control(1, 0, button2);
    layout.set_control(2, 0, label);
    layout.set_control(3, 0, button3);
    layout.set_control(4, 0, button4);

    layout.set_horizontal_margin(0, 5.0);
    layout.set_horizontal_margin(1, 10.0);
    layout.set_horizontal_margin(2, 5.0);
    layout.set_horizontal_margin(3, 5.0);

    layout
}

fn layout(data: &Rc<RefCell<EditData>>) -> Layout {
    let layout = Layout::new(1, 3);
    let layout2 = text_controls(&data);
    let layout3 = apply_buttons(&data);

    let text = TextView::new();
    text.set_editable(true);
    text.set_show_select(true);

    layout.set_control(0, 0, layout2);
    layout.set_control(0, 1, text);
    layout.set_control(0, 2, layout3);

    layout.set_horizontal_align(0, 2, Align::Right);
    layout.set_vertical_margin(0, 10.0);
    layout.set_vertical_margin(1, 10.0);
    layout.set_tabstop(0, 1, true);

    data.borrow_mut().text = Some(text);

    layout
}

pub fn editor() -> Panel {
    let data = Rc::new(RefCell::new(EditData::default()));

    let panel = Panel::new();
    let layout = layout(&data);
    set_params(&data);
    panel.add_layout(layout);
    panel
}
