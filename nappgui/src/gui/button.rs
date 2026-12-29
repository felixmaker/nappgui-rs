use std::{
    ffi::{CStr, CString},
    rc::Rc,
};

use crate::{
    draw_2d::{Font, Image},
    gui::{define_object, event::ButtonEvent, listener, Callback},
    types::{GuiPosition, GuiState},
};

use nappgui_sys::{
    button_OnClick, button_check, button_check3, button_flat, button_flatgle, button_font,
    button_get_font, button_get_height, button_get_image, button_get_image_alt, button_get_state,
    button_get_text, button_hpadding, button_image, button_image_alt, button_image_pos,
    button_push, button_radio, button_state, button_text, button_text_alt, button_tooltip,
    button_vpadding, button_width,
};

#[derive(Default)]
pub(crate) struct ButtonProps {
    on_click: Callback<ButtonEvent>,
}

define_object!(Button, ButtonInner, Button, ButtonProps);

impl Button {
    /// Creates a push button (e.g. "Accept", "Cancel") (`button_push`).
    pub fn new() -> Self {
        unsafe { Self::from_raw(button_push()) }
    }

    /// Creates a two-state checkbox (`button_check`).
    pub fn new_check() -> Self {
        unsafe { Self::from_raw(button_check()) }
    }

    /// Creates a three-state checkbox (`button_check3`).
    pub fn new_check3() -> Self {
        unsafe { Self::from_raw(button_check3()) }
    }

    /// Creates a radio button (`button_radio`).
    pub fn new_radio() -> Self {
        unsafe { Self::from_raw(button_radio()) }
    }

    /// Creates a flat button suitable for toolbars (`button_flat`).
    pub fn new_flat() -> Self {
        unsafe { Self::from_raw(button_flat()) }
    }

    /// Creates a flat toggle button that alternates between `On` and `Off` when clicked (`button_flatgle`).
    pub fn new_flatgle() -> Self {
        unsafe { Self::from_raw(button_flatgle()) }
    }

    /// Sets the click event handler (`button_OnClick`).
    pub fn set_on_click_handler<F>(&self, callback: F)
    where
        F: Fn(&ButtonEvent) + 'static,
    {
        self.inner(|object| *object.props.on_click.borrow_mut() = Some(Rc::new(callback)));
        let listener = listener!(self.as_ptr(), ButtonInner, on_click(ButtonEvent));
        unsafe { button_OnClick(self.as_ptr(), listener) };
    }

    /// Sets the minimum/default width for a push button (`button_width`).
    ///
    /// Does not apply to flat, check, or radio buttons.
    pub fn set_width(&self, width: f32) {
        unsafe { button_width(self.as_ptr(), width) };
    }

    /// Sets the button text (`button_text`).
    ///
    /// On flat buttons, this text is used as a tooltip.
    pub fn set_text(&self, text: &str) {
        let text = CString::new(text).unwrap();
        unsafe { button_text(self.as_ptr(), text.as_ptr()) };
    }

    /// Sets the alternate text shown when a flat toggle button is in `GuiState::On` (`button_text_alt`).
    pub fn set_text_alt(&self, text: &str) {
        let text = CString::new(text).unwrap();
        unsafe { button_text_alt(self.as_ptr(), text.as_ptr()) };
    }

    /// Sets the button font (`button_font`).
    pub fn set_font(&self, font: &Font) {
        unsafe { button_font(self.as_ptr(), font.as_ptr()) };
    }

    /// Sets the icon displayed on the button (`button_image`).
    ///
    /// Not applicable to checkboxes or radio buttons.
    pub fn set_image(&self, image: &Image) {
        unsafe { button_image(self.as_ptr(), image.as_ptr()) };
    }

    /// Sets the alternate icon shown when a flat toggle button is in `GuiState::On` (`button_image_alt`).
    pub fn set_image_alt(&self, image: &Image) {
        unsafe { button_image_alt(self.as_ptr(), image.as_ptr()) };
    }

    /// Sets the icon position relative to the button text (`button_image_pos`).
    ///
    /// Only applicable to flat and flat-toggle buttons.
    pub fn set_image_position(&self, position: GuiPosition) {
        unsafe { button_image_pos(self.as_ptr(), position.into()) };
    }

    /// Sets the button state (`button_state`). Not applicable to push buttons.
    pub fn set_state(&self, state: GuiState) {
        unsafe { button_state(self.as_ptr(), state as _) };
    }

    /// Sets the tooltip shown when hovering over the button (`button_tooltip`).
    pub fn set_tooltip(&self, text: &str) {
        let text = CString::new(text).unwrap();
        unsafe { button_tooltip(self.as_ptr(), text.as_ptr()) };
    }

    /// Sets the inner horizontal padding (`button_hpadding`).
    pub fn set_hpadding(&self, padding: f32) {
        unsafe { button_hpadding(self.as_ptr(), padding) };
    }

    /// Sets the inner vertical padding (`button_vpadding`).
    pub fn set_vpadding(&self, padding: f32) {
        unsafe { button_vpadding(self.as_ptr(), padding) };
    }

    /// Returns the button state (`button_get_state`). Not applicable to push buttons.
    pub fn state(&self) -> GuiState {
        let state = unsafe { button_get_state(self.as_ptr()) };
        GuiState::try_from(state).unwrap()
    }

    /// Returns the button text (`button_get_text`), or an empty string if null.
    pub fn text(&self) -> String {
        let text = unsafe { button_get_text(self.as_ptr()) };
        if text.is_null() {
            return String::new();
        }
        let text = unsafe { CStr::from_ptr(text) };
        text.to_string_lossy().into_owned()
    }

    /// Returns a cloned copy of the button font (`button_get_font`), or `None` for
    /// flat/flat-toggle buttons that do not have a font assigned.
    pub fn font(&self) -> Option<Font> {
        let font = unsafe { button_get_font(self.as_ptr()) };
        if font.is_null() {
            return None;
        }
        Some(unsafe { Font::from_raw_cloned(font as _) })
    }

    /// Returns a cloned copy of the button icon (`button_get_image`), if any.
    pub fn image(&self) -> Option<Image> {
        let image = unsafe { button_get_image(self.as_ptr()) };
        if image.is_null() {
            return None;
        }
        Some(unsafe { Image::from_raw_cloned(image) })
    }

    /// Returns a cloned copy of the alternate button icon (`button_get_image_alt`), if any.
    pub fn image_alt(&self) -> Option<Image> {
        let image = unsafe { button_get_image_alt(self.as_ptr()) };
        if image.is_null() {
            return None;
        }
        Some(unsafe { Image::from_raw_cloned(image) })
    }

    /// Returns the current height of the button (`button_get_height`).
    pub fn height(&self) -> f32 {
        unsafe { button_get_height(self.as_ptr()) }
    }
}

impl Button {
    /// Sets an application-defined numeric tag (`button_tag`).
    pub fn set_tag(&self, tag: u32) {
        unsafe { nappgui_sys::button_tag(self.as_ptr(), tag) }
    }
    /// Returns the application-defined numeric tag (`button_get_tag`).
    pub fn tag(&self) -> u32 {
        unsafe { nappgui_sys::button_get_tag(self.as_ptr()) }
    }
}
