use nappgui::prelude::*;
use nappgui_macros::DataBind;

#[derive(DataBind)]
struct BasicTypes {
    bool_val: NappguiBoolean,
    int32_val: NappguiInt,
    real32_val: f32,
    str_val: NappguiString,
}

pub fn guibind() -> Panel {
    let _ = BasicTypes::dbind_register();

    let panel = Panel::new();
    let layout = Layout::new(2, 4);

    let lbl_bool = Label::new();
    lbl_bool.set_text("Check:");
    let check = Button::new_check();
    check.set_text("Boolean value");

    let lbl_i32 = Label::new();
    lbl_i32.set_text("Int32:");
    let edit_i32 = Edit::new();

    let lbl_f32 = Label::new();
    lbl_f32.set_text("Real32:");
    let edit_f32 = Edit::new();

    let lbl_str = Label::new();
    lbl_str.set_text("String:");
    let edit_str = Edit::new();

    layout.set_control(0, 0, lbl_bool);
    layout.set_control(1, 0, check);
    layout.set_control(0, 1, lbl_i32);
    layout.set_control(1, 1, edit_i32);
    layout.set_control(0, 2, lbl_f32);
    layout.set_control(1, 2, edit_f32);
    layout.set_control(0, 3, lbl_str);
    layout.set_control(1, 3, edit_str);

    layout.dbind("BasicTypes");
    layout.dbind_cell(1, 0, "bool_val");
    layout.dbind_cell(1, 1, "int32_val");
    layout.dbind_cell(1, 2, "real32_val");
    layout.dbind_cell(1, 3, "str_val");

    layout.set_horizontal_margin(0, 10.0);
    layout.set_vertical_margin(0, 5.0);
    layout.set_vertical_margin(1, 5.0);
    layout.set_vertical_margin(2, 5.0);
    layout.set_margin(10.0, 10.0, 10.0, 10.0);
    panel.add_layout(layout);
    panel
}
