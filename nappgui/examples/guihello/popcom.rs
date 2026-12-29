use std::{cell::RefCell, rc::Rc};

use crate::res::*;
use nappgui::prelude::*;

struct PopUpData {
    popup: Option<PopUp>,
}

fn popups(layout: &Layout, data: &Rc<RefCell<PopUpData>>) {
    let label1 = Label::new();
    label1.set_text("Language:");
    let label2 = Label::new();
    label2.set_text("Color:");
    let popup1 = PopUp::new();
    let popup2 = PopUp::new();

    popup1.add_element("English", Some(gui_image(UKING_PNG)));
    popup1.add_element("Español", Some(gui_image(SPAIN_PNG)));
    popup1.add_element("Portugues", Some(gui_image(PORTUGAL_PNG)));
    popup1.add_element("Italiana", Some(gui_image(ITALY_PNG)));
    popup1.add_element("Tiếng Việt", Some(gui_image(VIETNAM_PNG)));
    popup1.add_element("России", Some(gui_image(RUSSIA_PNG)));
    popup1.add_element("日本語", Some(gui_image(JAPAN_PNG)));
    popup2.add_element("Red", Some(gui_image(RED_PNG)));
    popup2.add_element("Blue", Some(gui_image(BLUE_PNG)));
    popup2.add_element("Green", Some(gui_image(GREEN_PNG)));
    popup2.add_element("Yellow", Some(gui_image(YELLOW_PNG)));
    popup2.add_element("Black", Some(gui_image(BLACK_PNG)));
    popup2.add_element("White", Some(gui_image(WHITE_PNG)));

    popup1.set_list_height(10);
    popup2.set_list_height(10);

    layout.set_control(0, 0, label1);
    layout.set_control(0, 1, label2);
    layout.set_control(1, 0, popup1);
    layout.set_control(1, 1, popup2);

    data.borrow_mut().popup = Some(popup1);
}

pub fn combos(layout: &Layout) {
    let label1 = Label::new();
    label1.set_text("Search:");
    let label2 = Label::new();
    label2.set_text("Folder:");

    let combo1 = Combo::new();
    let combo2 = Combo::new();

    combo1.add_element("Search", None);
    combo1.add_element("Disk", None);
    combo1.add_element("Edit", None);

    combo2.add_element("/home/fran/Desktop", None);
    combo2.add_element("/usr/include", None);
    combo2.add_element("/mnt/volume1", None);
    combo2.add_element("/etc/html/log.txt", None);

    layout.set_control(2, 0, label1);
    layout.set_control(2, 1, label2);
    layout.set_control(3, 0, combo1);
    layout.set_control(3, 1, combo2);
}

pub fn popup_combo() -> Panel {
    let data = Rc::new(RefCell::new(PopUpData { popup: None }));

    let panel = Panel::new();
    let layout = Layout::new(4, 4);
    let button1 = Button::new();
    button1.set_text("Add elem to PopUp");
    let button2 = Button::new();
    button2.set_text("Clear PopUp");

    let data1 = data.clone();
    button1.set_on_click_handler(move |_| {
        if let Some(popup) = &data1.borrow_mut().popup {
            popup.add_element("Español", None);
        }
    });

    let data2 = data.clone();
    button2.set_on_click_handler(move |_| {
        if let Some(popup) = &data2.borrow_mut().popup {
            popup.clear();
        }
    });

    popups(&layout, &data);
    combos(&layout);

    layout.set_control(1, 2, button1);
    layout.set_control(1, 3, button2);

    layout.set_margin(10., 10., 10., 10.);
    layout.set_vertical_margin(0, 10.);
    layout.set_vertical_margin(1, 10.);
    layout.set_vertical_margin(2, 5.);
    layout.set_horizontal_margin(0, 5.);
    layout.set_horizontal_margin(1, 10.);
    layout.set_horizontal_margin(2, 5.);

    layout.set_horizontal_size(1, 150.);
    layout.set_horizontal_size(3, 150.);

    panel.add_layout(layout);
    panel
}
