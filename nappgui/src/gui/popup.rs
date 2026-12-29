use std::rc::Rc;

use crate::{
    draw_2d::Image,
    gui::{define_object, event::ButtonEvent, listener, Callback},
};

use nappgui_sys::{
    popup_OnSelect, popup_add_elem, popup_clear, popup_count, popup_create, popup_del_elem, popup_get_image,
    popup_get_selected, popup_get_text, popup_ins_elem, popup_list_height, popup_selected, popup_set_elem,
    popup_tooltip,
};

#[derive(Default)]
pub(crate) struct PopUpProps {
    on_select: Callback<ButtonEvent>,
}

define_object!(PopUp, PopUpInner, PopUp, PopUpProps);

impl PopUp {
    /// Creates a drop-down popup button (`popup_create`).
    pub fn new() -> Self {
        let popup = unsafe { popup_create() };
        Self::from_raw(popup)
    }

    /// Sets the selection change handler (`popup_OnSelect`).
    pub fn set_on_select_handler<F>(&self, callback: F)
    where
        F: Fn(&ButtonEvent) + 'static,
    {
        self.inner(|inner| *inner.props.on_select.borrow_mut() = Some(Rc::new(callback)));
        let listener = listener!(self.as_ptr(), PopUpInner, on_select(ButtonEvent));
        unsafe { popup_OnSelect(self.as_ptr(), listener) }
    }

    /// Sets the tooltip shown when hovering over the control (`popup_tooltip`).
    pub fn set_tooltip(&self, text: &str) {
        let text = std::ffi::CString::new(text).unwrap();
        unsafe { popup_tooltip(self.as_ptr(), text.as_ptr()) }
    }

    /// Appends an item with an optional icon (`popup_add_elem`).
    pub fn add_element(&self, text: &str, image: Option<&Image>) {
        let text = std::ffi::CString::new(text).unwrap();
        let image = image.map(|image| image.as_ptr()).unwrap_or(std::ptr::null_mut());
        unsafe { popup_add_elem(self.as_ptr(), text.as_ptr(), image) }
    }

    /// Updates the text and optional icon of the item at `index` (`popup_set_elem`).
    pub fn set_element(&self, index: u32, text: &str, image: Option<&Image>) {
        let text = std::ffi::CString::new(text).unwrap();
        let image = image.map(|image| image.as_ptr()).unwrap_or(std::ptr::null_mut());
        unsafe { popup_set_elem(self.as_ptr(), index, text.as_ptr(), image) }
    }

    /// Inserts an item with an optional icon before `index` (`popup_ins_elem`).
    pub fn insert_element(&self, index: u32, text: &str, image: Option<&Image>) {
        let text = std::ffi::CString::new(text).unwrap();
        let image = image.map(|image| image.as_ptr()).unwrap_or(std::ptr::null_mut());
        unsafe { popup_ins_elem(self.as_ptr(), index, text.as_ptr(), image) }
    }

    /// Removes the item at `index` (`popup_del_elem`).
    pub fn remove_element(&self, index: u32) {
        unsafe { popup_del_elem(self.as_ptr(), index) }
    }

    /// Removes all items from the popup list (`popup_clear`).
    pub fn clear(&self) {
        unsafe { popup_clear(self.as_ptr()) }
    }

    /// Returns the number of items in the list (`popup_count`).
    pub fn count(&self) -> u32 {
        unsafe { popup_count(self.as_ptr()) }
    }

    /// Sets the number of visible items in the drop-down list (`popup_list_height`).
    pub fn set_list_height(&self, elems: u32) {
        unsafe { popup_list_height(self.as_ptr(), elems) }
    }

    /// Selects the item at `index` (`popup_selected`).
    pub fn set_selected(&self, index: u32) {
        unsafe { popup_selected(self.as_ptr(), index) }
    }

    /// Returns the zero-based index of the selected item (`popup_get_selected`).
    pub fn selected(&self) -> u32 {
        unsafe { popup_get_selected(self.as_ptr()) }
    }

    /// Returns the text of the item at `index` (`popup_get_text`), or an empty string if null.
    pub fn text(&self, index: u32) -> String {
        let text = unsafe { popup_get_text(self.as_ptr(), index) };
        if text.is_null() {
            return String::new();
        }
        let text = unsafe { std::ffi::CStr::from_ptr(text) };
        text.to_string_lossy().into_owned()
    }

    /// Returns a cloned copy of the icon at `index`, if any (`popup_get_image`).
    pub fn image(&self, index: u32) -> Option<Image> {
        let image = unsafe { popup_get_image(self.as_ptr(), index) };
        if image.is_null() {
            return None;
        }
        Some(unsafe { Image::from_raw_cloned(image) })
    }
}
