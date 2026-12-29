use std::{
    ffi::{CStr, CString},
    rc::Rc,
};

use crate::{
    draw_2d::{Color, Font},
    gui::{define_object, event::MouseEvent, listener, Callback},
    types::{Align, Ellipsis, FontStyle},
};

use nappgui_sys::{
    label_OnClick, label_align, label_bgcolor, label_bgcolor_over, label_color, label_color_over, label_create,
    label_font, label_get_font, label_get_text, label_multiline, label_size_text, label_style_over, label_text,
    label_trim, label_width,
};

#[derive(Default)]
pub(crate) struct LabelProps {
    on_click: Callback<MouseEvent>,
}

define_object!(Label, LabelInner, Label, LabelProps);

impl Label {
    /// Creates a text label control (`label_create`).
    pub fn new() -> Label {
        unsafe { Label::from_raw(label_create()) }
    }

    /// Sets the default width of the label (`label_width`).
    ///
    /// By default a label fits its text; use this with [`Label::set_multiline`] or
    /// when forcing a fixed natural width.
    pub fn set_width(&self, width: f32) {
        unsafe { label_width(self.as_ptr(), width) };
    }

    /// Sets the click event handler (`label_OnClick`).
    pub fn set_on_click_handler<F>(&self, callback: F)
    where
        F: Fn(&MouseEvent) + 'static,
    {
        self.inner(|inner| *inner.props.on_click.borrow_mut() = Some(Rc::new(callback)));
        let listener = listener!(self.as_ptr(), LabelInner, on_click(MouseEvent));
        unsafe { label_OnClick(self.as_ptr(), listener) };
    }

    /// Sets the displayed text (`label_text`).
    pub fn set_text(&self, text: &str) {
        let text = CString::new(text).unwrap();
        unsafe {
            label_text(self.as_ptr(), text.as_ptr());
        }
    }

    /// Sets the reference text used to compute the label's natural size (`label_size_text`).
    pub fn set_text_sized(&self, text: &str) {
        let text = CString::new(text).unwrap();
        unsafe {
            label_size_text(self.as_ptr(), text.as_ptr());
        }
    }

    /// Sets the label font (`label_font`).
    pub fn set_font(&self, font: &Font) {
        unsafe { label_font(self.as_ptr(), font.as_ptr()) }
    }

    /// Sets font style modifiers applied while the pointer hovers over the label (`label_style_over`).
    pub fn set_style_over(&self, style: FontStyle) {
        unsafe {
            label_style_over(self.as_ptr(), style.bits());
        }
    }

    /// Enables or disables multi-line wrapping (`label_multiline`).
    pub fn set_multiline(&self, multiline: bool) {
        unsafe { label_multiline(self.as_ptr(), multiline as _) };
    }

    /// Sets the horizontal text alignment (`label_align`).
    pub fn set_align(&self, align: Align) {
        unsafe {
            label_align(self.as_ptr(), align as _);
        }
    }

    /// Sets the text foreground color (`label_color`).
    pub fn set_color(&self, color: Color) {
        unsafe {
            label_color(self.as_ptr(), color.inner);
        }
    }

    /// Sets the text foreground color while hovered (`label_color_over`).
    pub fn set_color_over(&self, color: Color) {
        unsafe {
            label_color_over(self.as_ptr(), color.inner);
        }
    }

    /// Sets the label background color (`label_bgcolor`).
    pub fn set_background_color(&self, color: Color) {
        unsafe {
            label_bgcolor(self.as_ptr(), color.inner);
        }
    }

    /// Sets the label background color while hovered (`label_bgcolor_over`).
    pub fn set_background_color_over(&self, color: Color) {
        unsafe {
            label_bgcolor_over(self.as_ptr(), color.inner);
        }
    }

    /// Configures ellipsis trimming when text overflows the label (`label_trim`).
    ///
    /// Has no effect on multi-line labels.
    pub fn trim(&self, ellipsis: Ellipsis) {
        unsafe { label_trim(self.as_ptr(), ellipsis as _) };
    }

    /// Returns the label text (`label_get_text`), or an empty string if null.
    pub fn text(&self) -> String {
        let text = unsafe { label_get_text(self.as_ptr()) };
        if text.is_null() {
            return String::new();
        }
        let text = unsafe { CStr::from_ptr(text) };
        text.to_string_lossy().into_owned()
    }

    /// Returns a cloned copy of the label's font (`label_get_font`).
    pub fn font(&self) -> Font {
        let font = unsafe { label_get_font(self.as_ptr()) };
        unsafe { Font::from_raw_cloned(font as _) }
    }
}
