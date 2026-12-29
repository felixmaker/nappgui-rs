use std::rc::Rc;

use nappgui_sys::{
    slider_OnMoved, slider_create, slider_get_value, slider_length, slider_steps, slider_tooltip, slider_value,
    slider_vertical,
};

use crate::gui::{Callback, define_object, event::SliderEvent, listener};

#[derive(Default)]
pub(crate) struct SliderProps {
    on_moved: Callback<SliderEvent>,
}

define_object!(Slider, SliderInner, Slider, SliderProps);

impl Slider {
    /// Creates a horizontal slider (`slider_create`).
    pub fn new() -> Self {
        unsafe { Slider::from_raw(slider_create()) }
    }

    /// Creates a vertical slider (`slider_vertical`).
    pub fn new_vertical() -> Self {
        unsafe { Slider::from_raw(slider_vertical()) }
    }

    /// Sets the natural length of the slider in pixels (`slider_length`). Default is `100.0`.
    pub fn set_length(&self, length: f32) {
        unsafe { slider_length(self.as_ptr(), length) }
    }

    /// Sets the handler invoked when the slider thumb moves (`slider_OnMoved`).
    pub fn set_on_moved_handler<F>(&self, handler: F)
    where
        F: Fn(&SliderEvent) + 'static,
    {
        self.inner(|inner| *inner.props.on_moved.borrow_mut() = Some(Rc::new(handler)));
        let listener = listener!(self.as_ptr(), SliderInner, on_moved(SliderEvent));
        unsafe { slider_OnMoved(self.as_ptr(), listener) }
    }

    /// Sets the tooltip shown when hovering over the slider (`slider_tooltip`).
    pub fn set_tooltip(&self, text: &str) {
        let text = std::ffi::CString::new(text).unwrap();
        unsafe {
            slider_tooltip(self.as_ptr(), text.as_ptr());
        }
    }

    /// Configures discrete steps instead of a continuous range (`slider_steps`).
    pub fn set_steps(&self, steps: u32) {
        unsafe {
            slider_steps(self.as_ptr(), steps);
        }
    }

    /// Sets the normalized slider value in the range `0.0..=1.0` (`slider_value`).
    pub fn set_value(&self, value: f32) {
        unsafe {
            slider_value(self.as_ptr(), value);
        }
    }

    /// Returns the normalized slider value in the range `0.0..=1.0` (`slider_get_value`).
    pub fn value(&self) -> f32 {
        unsafe { slider_get_value(self.as_ptr()) }
    }
}
