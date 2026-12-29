use std::{cell::RefCell, rc::Rc};

use nappgui::prelude::*;

#[derive(Default)]
struct Data {
    button: [Option<Button>; 2],
    popup: [Option<PopUp>; 2],
    updown: [Option<UpDown>; 2],
    view: [Option<View>; 2],
    text: [Option<TextView>; 2],
    focus: [bool; 2],
}

fn i_layout(data: &Rc<RefCell<Data>>, tabstop: usize) -> Layout {
    let layout = Layout::new(1, 2);
    let layout1 = Layout::new(6, 1);
    let layout2 = Layout::new(4, 1);

    let button = Button::new();
    button.set_text("This is a button");
    let data1 = data.clone();
    button.set_on_click_handler(move |_| {
        if let Some(text) = data1.borrow().text[tabstop] {
            text.write("Button click\n");
        }
    });

    let popup = PopUp::new();
    popup.add_element("Option 1", None);
    popup.add_element("Option 2", None);

    let data2 = data.clone();
    popup.set_on_select_handler(move |params| {
        if let Some(text) = data2.borrow().text[tabstop] {
            text.write(&format!("Popup select {}\n", params.index));
        }
    });

    let edit = Edit::new();
    edit.set_text("VALID_TEXT");
    edit.set_on_change_handler(move |params| params.text == "VALID_TEXT");

    let combo = Combo::new();
    combo.set_text("ComboBox");
    let slider = Slider::new();
    let updown = UpDown::new();

    layout1.set_control(0, 0, button);
    layout1.set_control(1, 0, popup);
    layout1.set_control(2, 0, edit);
    layout1.set_control(3, 0, combo);
    layout1.set_control(4, 0, slider);
    layout1.set_control(5, 0, updown);

    let view = View::new_custom(false, true);
    let data1 = data.clone();
    view.set_on_draw_handler(move |params| {
        let focused = data1.borrow().focus[tabstop];
        let color = if focused {
            Color::red(255)
        } else {
            Color::blue(230)
        };
        params.context.clear(color);
    });

    let data1 = data.clone();
    view.set_on_focus_handler(move |focus| {
        data1.borrow_mut().focus[tabstop] = *focus;
    });

    let text = TextView::new();
    text.write("Hello text!\n");

    let mut table = TableView::new();
    let list = ListBox::new();
    list.add_element("Elem 1", None);
    list.add_element("Elem 2", None);

    table.set_on_data_handler(|params| match params {
        TableDataParams::TableNCols => TableDataResult::TableNCols(10),
        TableDataParams::TableCell(pos) => TableDataResult::TableCell(TableCellEvent {
            text: format!("Cell {}, {}", pos.x, pos.y),
            align: Align::Left,
            icon: Some(Image::from_pixels(
                1,
                1,
                nappgui_sys::_pixformat_t_ekRGBA32,
                &[0, 0, 0, 0],
                None,
            )),
        }),
        _ => TableDataResult::None,
    });

    table.add_column();
    table.add_column();
    table.set_column_width(0, 100.0);
    table.set_header_title(0, "Column 0");
    table.set_column_width(1, 100.0);
    table.set_header_title(1, "Column 1");
    table.update();

    layout2.set_control(0, 0, view);
    layout2.set_control(1, 0, text);
    layout2.set_control(2, 0, list);
    layout2.set_control(3, 0, table);

    layout.set_control(0, 0, layout1);
    layout.set_control(0, 1, layout2);

    layout.set_horizontal_align(0, 0, Align::Left);
    layout.set_horizontal_align(0, 1, Align::Left);

    layout1.set_horizontal_margin(0, 10.0);
    layout1.set_horizontal_margin(1, 10.0);
    layout1.set_horizontal_margin(2, 10.0);
    layout1.set_horizontal_margin(3, 10.0);
    layout1.set_horizontal_margin(4, 10.0);

    layout2.set_horizontal_margin(0, 10.0);
    layout2.set_horizontal_margin(1, 10.0);
    layout2.set_horizontal_margin(2, 10.0);

    layout.set_vertical_margin(0, 10.0);

    data.borrow_mut().button[tabstop] = Some(button);
    data.borrow_mut().popup[tabstop] = Some(popup);
    data.borrow_mut().text[tabstop] = Some(text);
    data.borrow_mut().view[tabstop] = Some(view);
    data.borrow_mut().updown[tabstop] = Some(updown);

    layout
}

pub fn tabstops() -> Panel {
    let data = Rc::new(RefCell::new(Data::default()));
    let panel = Panel::new();
    let layout = Layout::new(1, 4);
    let label1 = Label::new();
    label1.set_text("Controls in the TabList");
    let label2 = Label::new();
    label2.set_text("Controls NOT in the TabList");

    let layout1 = i_layout(&data, 0);
    let layout2 = i_layout(&data, 1);

    layout.set_control(0, 0, label1);
    layout.set_control(0, 1, layout1);
    layout.set_control(0, 2, label2);
    layout.set_control(0, 3, layout2);

    layout.set_vertical_margin(0, 10.0);
    layout.set_vertical_margin(1, 10.0);
    layout.set_vertical_margin(2, 10.0);

    panel.add_layout(layout);
    panel
}
