use crate::res::*;
use nappgui::prelude::*;

fn full_listbox() -> ListBox {
    let listbox = ListBox::new();
    listbox.size(150.0, 200.0);
    listbox.add_element("Sales presentation", Some(gui_image(POWERPOINT_PNG)));
    listbox.add_element("Balance 2017", Some(gui_image(POWERPOINT_PNG)));
    listbox.add_element("The Last of Us Analysis", Some(gui_image(POWERPOINT_PNG)));
    listbox.add_element("Phone list", Some(gui_image(ACCESS_PNG)));
    listbox.add_element("Customer database", Some(gui_image(ACCESS_PNG)));
    listbox.add_element("My first book", Some(gui_image(WORD_PNG)));
    listbox.add_element("Letter to April", Some(gui_image(WORD_PNG)));
    listbox.add_element("Cookbook Recipes", Some(gui_image(WORD_PNG)));
    listbox.add_element("Dog playing piano", Some(gui_image(JPG_PNG)));
    listbox.add_element("Hollidays 2019", Some(gui_image(JPG_PNG)));
    listbox.add_element("Amanda's party", Some(gui_image(JPG_PNG)));
    listbox.add_element("Flying", Some(gui_image(JPG_PNG)));
    listbox.add_element("The C Programing Language", Some(gui_image(PDF_PNG)));
    listbox.add_element("Graphics Programing with GDI+", Some(gui_image(PDF_PNG)));
    listbox.add_element("Personal finances", Some(gui_image(EXCEL_PNG)));
    listbox.add_element("Stocks 2017", Some(gui_image(EXCEL_PNG)));
    listbox.add_element("Website Dashboard", Some(gui_image(EXCEL_PNG)));
    listbox.add_element("Open Issues", Some(gui_image(DOCUMENT_PNG)));
    listbox.add_element("TODO List", Some(gui_image(DOCUMENT_PNG)));
    listbox.select(0, true);
    listbox
}

fn image_listbox() -> ListBox {
    let listbox = ListBox::new();
    listbox.size(150.0, 200.0);
    listbox.add_element("Spain", Some(gui_image(SPAIN_PNG)));
    listbox.add_element("Italy", Some(gui_image(ITALY_PNG)));
    listbox.add_element("United Kingdom", Some(gui_image(UKING_PNG)));
    listbox.add_element("Vietnam", Some(gui_image(VIETNAM_PNG)));
    listbox.add_element("Russia", Some(gui_image(RUSSIA_PNG)));
    listbox.add_element("Portugal", Some(gui_image(PORTUGAL_PNG)));
    listbox.add_element("Japan", Some(gui_image(JAPAN_PNG)));
    listbox.add_element("Disk", Some(gui_image(DISK16_PNG)));
    listbox.add_element("Edit", Some(gui_image(EDIT16_PNG)));
    listbox.add_element("Folder", Some(gui_image(FOLDER16_PNG)));
    listbox.add_element("Restore", Some(gui_image(RESTORE16_PNG)));
    listbox.add_element("Search", Some(gui_image(SEARCH16_PNG)));
    listbox.add_element("Error", Some(gui_image(ERROR16_PNG)));
    listbox.select(0, true);
    listbox
}

fn simple_listbox() -> ListBox {
    let listbox = ListBox::new();
    listbox.size(150.0, 200.0);
    listbox.add_element("Item 1", None);
    listbox.add_element("Item 2", None);
    listbox.add_element("Item 3", None);
    listbox.add_element("Item 4", None);

    listbox.set_color(0, Color::red(255));
    listbox.set_color(1, Color::green(255));
    listbox.set_color(2, Color::blue(255));

    listbox.select(0, true);
    listbox
}

pub fn listboxes() -> Panel {
    let panel = Panel::new();
    let layout = Layout::new(3, 2);

    let label1 = Label::new();
    label1.set_text("Simple ListBox");
    let label2 = Label::new();
    label2.set_text("With Images");
    let label3 = Label::new();
    label3.set_text("Checks and Multiselect");

    let listbox1 = simple_listbox();
    let listbox2 = image_listbox();
    let listbox3 = full_listbox();

    layout.set_control(0, 0, label1);
    layout.set_control(1, 0, label2);
    layout.set_control(2, 0, label3);

    layout.set_control(0, 1, listbox1);
    layout.set_control(1, 1, listbox2);
    layout.set_control(2, 1, listbox3);

    layout.set_horizontal_margin(0, 10.);
    layout.set_horizontal_margin(1, 10.);
    layout.set_vertical_margin(0, 5.);

    panel.add_layout(layout);
    panel
}
