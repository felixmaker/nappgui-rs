use nappgui::prelude::*;
use crate::res::*;

fn set_rtf(text: &TextView) {
    let (rtf, rtf_size) = gui_file(TEXTVIEW_RTF);
    let stream = Stream::from_block(rtf, rtf_size as _);
    text.set_rtf(&stream);
}

fn set_hard_coding(text: &TextView) {
    text.set_line_spacing(1.15);
    text.set_after_space(10.0);
    text.set_font_family("Arial");
    text.set_font_size(16.0);
    text.write("What is Lorem Ipsum?\n");
    text.set_font_size(11.0);
    text.write("Lorem Ipsum ");
    text.set_font_style(FontStyle::Bold);
    text.write("is simply");
    text.set_font_style(FontStyle::Normal);
    text.write(" dummy text of the ");
    text.set_font_style(FontStyle::Italic);
    text.write("printing and typesetting ");
    text.set_font_style(FontStyle::Normal);
    text.write("industry. ");
    text.set_font_size(16.0);
    text.set_color(Color::rgb(255, 0, 0));
    text.write("Lorem Ipsum ");
    text.set_font_size(11.0);
    text.write("has been the ");
    text.set_font_family("Courier New");
    text.set_font_size(14.0);
    text.write("[industry's standard] ");
    text.set_font_family("Arial");
    text.set_font_size(11.0);
    text.set_font_style(FontStyle::Underlined);
    text.write("dummy text");
    text.set_font_style(FontStyle::Normal);
    text.write(" ever ");
    text.set_font_style(FontStyle::StrikeOut);
    text.write("since the 1500s");
    text.set_font_style(FontStyle::Normal);
    text.write(", when an ");
    text.set_color(Color::rgb(0, 176, 80));
    text.write("unknown printer ");
    text.write("took a galley of type and scrambled it to make a type specimen book");
    text.set_font_style(FontStyle::Italic);
    text.set_color(Color::rgb(0, 77, 187));
    text.set_background_color(Color::rgb(192, 192, 192));
    text.write(". It has survived not only five centuries");
    text.set_font_style(FontStyle::Normal);
    text.set_color(Color::rgb(0, 0, 0));
    text.set_background_color(Color::rgb(255, 255, 255));
    text.write(
        ", but also the leap into electronic typesetting, remaining essentially unchanged.",
    );
}

pub fn textviews() -> Panel {
    let panel = Panel::new();
    let layout = Layout::new(1, 4);

    let label1 = Label::new();
    label1.set_text("From RTF data");
    let label2 = Label::new();
    label2.set_text("Hard coding");
    let text1 = TextView::new();
    let text2 = TextView::new();

    set_rtf(&text1);
    set_hard_coding(&text2);

    text1.set_size(450.0, 250.0);
    text2.set_size(450.0, 250.0);

    layout.set_control(0, 0, label1);
    layout.set_control(0, 1, text1);
    layout.set_control(0, 2, label2);
    layout.set_control(0, 3, text2);

    layout.set_vertical_margin( 0, 5.0);
    layout.set_vertical_margin( 1, 10.0);
    layout.set_vertical_margin( 2, 5.0);

    panel.add_layout(layout);
    panel
}
