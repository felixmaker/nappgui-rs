use super::{define_object, event::ButtonEvent, listener, Callback};
use crate::{draw_2d::Image, types::GuiPosition};
use std::{
    ffi::{CStr, CString},
    rc::Rc,
};

#[derive(Default)]
pub(crate) struct TabsProps {
    on_select: Callback<ButtonEvent>,
}
define_object!(Tabs, TabsInner, Tabs, TabsProps);

impl Tabs {
    /// Create a tab strip at the indicated edge (tabs_create).
    pub fn new(position: GuiPosition) -> Self {
        assert!(position != GuiPosition::None, "tabs require an edge");
        Self::from_raw(unsafe { nappgui_sys::tabs_create(position as _) })
    }
    /// Handle tab selection (tabs_OnSelect).
    pub fn set_on_select_handler<F: Fn(&ButtonEvent) + 'static>(&self, handler: F) {
        self.inner(|x| *x.props.on_select.borrow_mut() = Some(Rc::new(handler)));
        let listener = listener!(self.as_ptr(), TabsInner, on_select(ButtonEvent));
        unsafe { nappgui_sys::tabs_OnSelect(self.as_ptr(), listener) }
    }
    /// Set the natural strip length (tabs_length).
    pub fn set_length(&self, length: f32) {
        unsafe { nappgui_sys::tabs_length(self.as_ptr(), length) }
    }
    /// Set the strip tooltip (tabs_tooltip).
    pub fn set_tooltip(&self, text: &str) {
        let text = CString::new(text).unwrap();
        unsafe { nappgui_sys::tabs_tooltip(self.as_ptr(), text.as_ptr()) }
    }
    /// Append a tab, optionally with an image (tabs_add_elem).
    pub fn add(&self, text: &str, image: Option<&Image>) {
        let text = CString::new(text).unwrap();
        unsafe {
            nappgui_sys::tabs_add_elem(
                self.as_ptr(),
                text.as_ptr(),
                image.map_or(std::ptr::null(), |i| i.as_ptr()),
            )
        }
    }
    /// Replace an existing tab (tabs_set_elem).
    pub fn set(&self, index: u32, text: &str, image: Option<&Image>) {
        assert!(index < self.count());
        let text = CString::new(text).unwrap();
        unsafe {
            nappgui_sys::tabs_set_elem(
                self.as_ptr(),
                index,
                text.as_ptr(),
                image.map_or(std::ptr::null(), |i| i.as_ptr()),
            )
        }
    }
    /// Insert a tab before index (tabs_ins_elem).
    pub fn insert(&self, index: u32, text: &str, image: Option<&Image>) {
        assert!(index <= self.count());
        let text = CString::new(text).unwrap();
        unsafe {
            nappgui_sys::tabs_ins_elem(
                self.as_ptr(),
                index,
                text.as_ptr(),
                image.map_or(std::ptr::null(), |i| i.as_ptr()),
            )
        }
    }
    /// Delete a tab (tabs_del_elem).
    pub fn delete(&self, index: u32) {
        assert!(index < self.count());
        unsafe { nappgui_sys::tabs_del_elem(self.as_ptr(), index) }
    }
    /// Delete every tab (tabs_clear).
    pub fn clear(&self) {
        unsafe { nappgui_sys::tabs_clear(self.as_ptr()) }
    }
    /// Number of tabs (tabs_count).
    pub fn count(&self) -> u32 {
        unsafe { nappgui_sys::tabs_count(self.as_ptr()) }
    }
    /// Select an existing tab (tabs_selected).
    pub fn set_selected(&self, index: u32) {
        assert!(index < self.count());
        unsafe { nappgui_sys::tabs_selected(self.as_ptr(), index) }
    }
    /// Current selection, or None (tabs_get_selected).
    pub fn selected(&self) -> Option<u32> {
        let i = unsafe { nappgui_sys::tabs_get_selected(self.as_ptr()) };
        (i != u32::MAX).then_some(i)
    }
    /// Copy a tab label (tabs_get_text).
    pub fn text(&self, index: u32) -> String {
        assert!(index < self.count());
        let text = unsafe { nappgui_sys::tabs_get_text(self.as_ptr(), index) };
        if text.is_null() {
            return String::new();
        }
        unsafe { CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned()
    }
    /// Clone a tab image, when present (tabs_get_image).
    pub fn image(&self, index: u32) -> Option<Image> {
        assert!(index < self.count());
        let ptr = unsafe { nappgui_sys::tabs_get_image(self.as_ptr(), index) };
        if ptr.is_null() {
            None
        } else {
            Some(unsafe { Image::from_raw_cloned(ptr) })
        }
    }
}
