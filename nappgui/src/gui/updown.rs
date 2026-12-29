use std::rc::Rc;

use nappgui_sys::{updown_OnClick, updown_create, updown_tooltip};

use crate::gui::{define_object, event::ButtonEvent, listener, Callback};

#[derive(Default)]
pub(crate) struct UpDownProps {
    on_click: Callback<ButtonEvent>,
}

define_object!(UpDown, UpDownInner, UpDown, UpDownProps);

impl UpDown {
    /// Creates an up-down stepper control (`updown_create`).
    pub fn new() -> Self {
        let updown = unsafe { updown_create() };
        UpDown::from_raw(updown)
    }

    /// Sets the click event handler (`updown_OnClick`).
    ///
    /// `ButtonEvent::index` is `0` for up and `1` for down.
    pub fn set_on_click_handler<F>(&self, handler: F)
    where
        F: Fn(&ButtonEvent) + 'static,
    {
        self.inner(|inner| *inner.props.on_click.borrow_mut() = Some(Rc::new(handler)));
        let listener = listener!(self.as_ptr(), UpDownInner, on_click(ButtonEvent));
        unsafe { updown_OnClick(self.as_ptr(), listener) }
    }

    /// Sets the tooltip shown when hovering over the control (`updown_tooltip`).
    pub fn set_tooltip(&self, tooltip: &str) {
        let tooltip = std::ffi::CString::new(tooltip).unwrap();
        unsafe { updown_tooltip(self.as_ptr(), tooltip.as_ptr()) }
    }
}
