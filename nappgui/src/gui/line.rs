use nappgui_sys::{line_horizontal, line_length, line_vertical};

use crate::gui::define_object;

#[derive(Default)]
pub(crate) struct LineProps {}

define_object!(Line, LineInner, Line, LineProps);

impl Line {
    /// Creates a horizontal separator line (`line_horizontal`).
    pub fn new() -> Self {
        unsafe { Line::from_raw(line_horizontal()) }
    }

    /// Creates a vertical separator line (`line_vertical`).
    pub fn new_vertical() -> Self {
        unsafe { Line::from_raw(line_vertical()) }
    }

    /// Sets the natural length of the line in pixels (`line_length`). Default is `100.0`.
    pub fn set_length(&self, length: f32) {
        unsafe {
            line_length(self.as_ptr(), length);
        }
    }
}
