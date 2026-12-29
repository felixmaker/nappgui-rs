use std::{cell::RefCell, rc::Rc};

use nappgui::prelude::*;

#[derive(Default)]
struct Data {
    table: Option<TableView>,
    text: Option<TextView>,
}

fn table_control_layout(data: &Rc<RefCell<Data>>) -> Layout {
    let layout = Layout::new(1, 6);
    let layout2 = Layout::new(3, 1);

    let button1 = Button::new();
    button1.set_text("Single select");
    let data1 = data.clone();
    button1.set_on_click_handler(move |_| {
        if let Some(table) = &mut data1.borrow_mut().table {
            table.set_multiselect(false, false);
        }
    });
    let button2 = Button::new();
    button2.set_text("Multi select");
    let data2 = data.clone();
    button2.set_on_click_handler(move |_| {
        if let Some(table) = &mut data2.borrow_mut().table {
            table.set_multiselect(true, false);
        }
    });

    let button3 = Button::new();
    button3.set_text("Preserve select");
    let data3 = data.clone();
    button3.set_on_click_handler(move |_| {
        if let Some(table) = &mut data3.borrow_mut().table {
            table.set_multiselect(true, true);
        }
    });

    let button4 = Button::new();
    button4.set_text("Resizable headers");
    let data4 = data.clone();
    button4.set_on_click_handler(move |params| {
        if let Some(table) = &mut data4.borrow_mut().table {
            table.set_header_resizable(params.state == GuiState::On);
        }
    });

    let button5 = Button::new();
    button5.set_text("Clickable headers");
    let data5 = data.clone();
    button5.set_on_click_handler(move |params| {
        if let Some(table) = &mut data5.borrow_mut().table {
            table.set_header_clickable(params.state == GuiState::On);
        }
    });

    let button6 = Button::new();
    button6.set_text("Freeze 0 and 1 columns");
    let data6 = data.clone();
    button6.set_on_click_handler(move |params| {
        if let Some(table) = &mut data6.borrow_mut().table {
            let freeze = if params.state == GuiState::On {
                1
            } else {
                u32::MAX
            };
            table.set_column_freeze(freeze as _);
        }
    });

    let button7 = Button::new();
    button7.set_text("Draw grid lines");
    let data7 = data.clone();
    button7.set_on_click_handler(move |params| {
        if let Some(table) = &mut data7.borrow_mut().table {
            table.set_grid(params.state == GuiState::On, params.state == GuiState::On);
        }
    });

    let button8 = Button::new();
    button8.set_text("Print selected rows");
    let data8 = data.clone();
    button8.set_on_click_handler(move |_| {
        if let Data {
            table: Some(table),
            text: Some(text),
        } = &*data8.borrow_mut()
        {
            if let Some(rows) = table.selected() {
                text.write(&format!(
                    "Selected rows: {}\n",
                    rows.iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<String>>()
                        .join(", ")
                ));
            }
        }
    });

    button1.set_state(GuiState::On);
    button4.set_state(GuiState::On);
    button5.set_state(GuiState::On);
    button6.set_state(GuiState::On);
    button7.set_state(GuiState::On);

    layout2.set_control(0, 0, button1);
    layout2.set_control(1, 0, button2);
    layout2.set_control(2, 0, button3);

    layout.set_control(0, 0, layout2);
    layout.set_control(0, 1, button4);
    layout.set_control(0, 2, button5);
    layout.set_control(0, 3, button6);
    layout.set_control(0, 4, button7);
    layout.set_control(0, 5, button8);

    layout2.set_horizontal_margin(0, 5.0);
    layout2.set_horizontal_margin(1, 5.0);
    layout.set_vertical_margin(0, 5.0);
    layout.set_vertical_margin(1, 5.0);
    layout.set_vertical_margin(2, 5.0);
    layout.set_vertical_margin(3, 5.0);
    layout.set_vertical_margin(4, 5.0);

    layout
}

pub fn table_view() -> Panel {
    let data = Rc::new(RefCell::new(Data::default()));
    let panel = Panel::new();
    let layout = Layout::new(1, 3);
    let layout2 = table_control_layout(&data);
    let mut table = TableView::new();
    let text = TextView::new();

    data.borrow_mut().table = Some(table);
    data.borrow_mut().text = Some(text);

    let table_title = [
        "Name",
        "Address",
        "City",
        "Age",
        "Value",
        "Extra\nData 1",
        "Extra\nData 2",
        "Extra\nData 3",
        "Extra\nData 4",
    ];

    let table_width = [100.0, 105.0, 50.0, 50.0, 170.0, 200.0, 200.0, 200.0, 200.0];

    for i in 0..=8 {
        table.add_column();
        table.set_header_title(i, table_title[i as usize]);
        table.set_column_width(i, table_width[i as usize]);
    }

    table.set_on_data_handler(|params| match params {
        TableDataParams::TableNCols => TableDataResult::TableNCols(100),
        TableDataParams::TableCell(pos) => TableDataResult::TableCell(TableCellEvent {
            text: format!("Row {}, Col {}", pos.y, pos.x),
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

    table.set_size(500.0, 300.0);
    table.set_multiselect(false, false);
    table.set_header_visible(true);
    table.set_grid(true, true);
    table.update();

    layout.set_control(0, 0, layout2);
    layout.set_control(0, 1, table);
    layout.set_control(0, 2, text);
    layout.set_vertical_margin(0, 5.0);
    layout.set_vertical_margin(1, 5.0);

    panel.add_layout(layout);
    panel
}
