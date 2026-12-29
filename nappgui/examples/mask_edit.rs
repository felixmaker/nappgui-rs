//! Demonstrates NAppGUI 1.7 `Mask` (positional and numeric masks) with `Edit` and `Combo`,
//! based on the official documentation at <https://www.nappgui.com/en/core/mask.html>.

use nappgui::osapp::*;
use nappgui::prelude::*;

struct App {
    _window: Window,
}

impl AppHandler for App {
    fn create() -> Self {
        let panel = Panel::new();
        let layout = Layout::new(2, 4);

        let date_mask = Mask::picture("99/99/9999", '_');
        let phone_mask = Mask::picture("(+34) 999 999 999", '_');
        let price_mask = Mask::number("@E 999,999.99");

        let lbl_date = Label::new();
        lbl_date.set_text("Date (DD/MM/YYYY):");
        let edit_date = Edit::new();
        edit_date.set_width(180.0);
        edit_date.set_mask(Some(&date_mask));

        let lbl_phone = Label::new();
        lbl_phone.set_text("Phone:");
        let edit_phone = Edit::new();
        edit_phone.set_width(180.0);
        edit_phone.set_mask(Some(&phone_mask));

        let lbl_price = Label::new();
        lbl_price.set_text("Amount (EU format):");
        let combo_price = Combo::new();
        combo_price.set_width(180.0);
        combo_price.set_editable(true);
        combo_price.set_mask(Some(&price_mask));
        combo_price.add_element("1.234,50", None);
        combo_price.add_element("99,95", None);

        let status = Label::new();
        status.set_text("Click Validate to inspect mask results");
        let btn_validate = Button::new();
        btn_validate.set_text("Validate");

        let dm = date_mask.clone();
        let pm = price_mask.clone();
        btn_validate.set_on_click_handler(move |_| {
            let formatted_date = dm.format(&edit_date.text());
            let parsed_price = pm.number_value(&combo_price.text(0));
            status.set_text(&format!(
                "date={formatted_date:?} price={parsed_price:?}"
            ));
        });

        layout.set_control(0, 0, lbl_date);
        layout.set_control(1, 0, edit_date);
        layout.set_control(0, 1, lbl_phone);
        layout.set_control(1, 1, edit_phone);
        layout.set_control(0, 2, lbl_price);
        layout.set_control(1, 2, combo_price);
        layout.set_control(0, 3, btn_validate);
        layout.set_control(1, 3, status);
        layout.set_horizontal_margin(0, 10.0);
        layout.set_vertical_margin(0, 6.0);
        layout.set_vertical_margin(1, 6.0);
        layout.set_vertical_margin(2, 10.0);
        layout.set_margin(10.0, 10.0, 10.0, 10.0);
        panel.add_layout(layout);

        let window = Window::new();
        window.set_panel(panel);
        window.set_title("Text Mask Demo");
        window.set_on_close_handler(|_| finish());
        window.show();

        Self { _window: window }
    }
}

fn main() {
    osmain::<App>();
}
