use nappgui::prelude::*;

const LABEL_01: &str = "Hello.";
const LABEL_02: &str = "Hello, I'm a Label.";
const LABEL_03: &str = "Hello, I'm a Label, longer than first.";
const LABEL_04: &str = "Hello, I'm a Label, longer than first and longer than second.";
const LABEL_05: &str =
    "Hello, I'm a Label, longer than first, longer than second and longer than third.";
const LABEL_06: &str = "Hello, I'm a Label, longer than first, longer than second, longer than third and longer than fourth.";
const LABEL_07: &str = "Mouse sensitive label";

fn width_popup(layout: &Layout) -> PopUp {
    let popup = PopUp::new();
    let layout = layout.clone();
    popup.add_element("Natural", None);
    popup.add_element("100px", None);
    popup.add_element("200px", None);
    popup.add_element("300px", None);
    popup.add_element("400px", None);
    popup.set_on_select_handler(move |params| {
        let width = match params.index {
            0 => 0,
            1 => 100,
            2 => 200,
            3 => 300,
            4 => 400,
            _ => 0,
        };
        layout.set_horizontal_size(0, width as _);
        layout.update();
    });
    popup
}

fn labels(multiline: bool) -> Panel {
    let panel = Panel::new();
    let layout = Layout::new(1, 7);
    let popup = width_popup(&layout);
    let label1 = Label::new();
    label1.set_text(LABEL_01);
    let label2 = Label::new();
    label2.set_text(LABEL_02);
    let label3 = Label::new();
    label3.set_text(LABEL_03);
    let label4 = Label::new();
    label4.set_text(LABEL_04);
    let label5 = Label::new();
    label5.set_text(LABEL_05);
    let label6 = Label::new();
    label6.set_text(LABEL_06);
    label1.set_multiline(multiline);
    label2.set_multiline(multiline);
    label3.set_multiline(multiline);
    label4.set_multiline(multiline);
    label5.set_multiline(multiline);
    label6.set_multiline(multiline);

    layout.set_control(0, 0, popup);
    layout.set_control(0, 1, label1);
    layout.set_control(0, 2, label2);
    layout.set_control(0, 3, label3);
    layout.set_control(0, 4, label4);
    layout.set_control(0, 5, label5);
    layout.set_control(0, 6, label6);

    layout.set_vertical_margin(0, 5f32);
    panel.add_layout(layout);
    panel
}

pub fn labels_single_line() -> Panel {
    labels(false)
}

pub fn labels_multi_line() -> Panel {
    labels(true)
}

pub fn labels_mouse_over() -> Panel {
    let panel = Panel::new();
    let layout = Layout::new(1, 5);
    let font_style = FontStyle::Normal;
    let font = Font::system(20f32, font_style);

    let label1 = Label::new();
    label1.set_text(LABEL_07);
    let label2 = Label::new();
    label2.set_text(LABEL_07);
    let label3 = Label::new();
    label3.set_text(LABEL_07);
    let label4 = Label::new();
    label4.set_text(LABEL_07);
    let label5 = Label::new();
    label5.set_text(LABEL_07);

    label1.set_font(&font);
    label2.set_font(&font);
    label3.set_font(&font);
    label4.set_font(&font);
    label5.set_font(&font);

    let color_red = Color::red(255);
    let color_blue = Color::blue(255);

    label1.set_color_over(color_red);
    label2.set_color_over(color_red);
    label3.set_color_over(color_red);
    label4.set_color_over(color_red);
    label5.set_color_over(color_red);

    label1.set_style_over(FontStyle::Bold);
    label2.set_style_over(FontStyle::Italic);
    label3.set_style_over(FontStyle::StrikeOut);
    label4.set_style_over(FontStyle::Underlined);

    label5.set_background_color_over(color_blue);

    layout.set_control(0, 0, label1);
    layout.set_control(0, 1, label2);
    layout.set_control(0, 2, label3);
    layout.set_control(0, 3, label4);
    layout.set_control(0, 4, label5);

    panel.add_layout(layout);
    panel
}
