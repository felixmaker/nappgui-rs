use nappgui_sys::{progress_create, progress_undefined, progress_value, progress_width};

use crate::gui::define_object;

#[derive(Default)]
pub(crate) struct ProgressProps {}

define_object!(Progress, ProgressInner, Progress, ProgressProps);

impl Progress {
    /// Creates a horizontal progress bar (`progress_create`).
    pub fn new() -> Self {
        let progress = unsafe { progress_create() };
        Self::from_raw(progress)
    }

    /// Sets the natural width of the progress bar in pixels (`progress_width`). Default is `100.0`.
    pub fn set_width(&self, width: f32) {
        unsafe { progress_width(self.as_ptr(), width) };
    }

    /// Starts or stops indeterminate (undefined) progress animation (`progress_undefined`).
    pub fn set_undefined(&self, running: bool) {
        unsafe { progress_undefined(self.as_ptr(), running as _) };
    }

    /// Sets the normalized progress value in the range `0.0..=1.0` (`progress_value`).
    pub fn set_value(&self, value: f32) {
        unsafe { progress_value(self.as_ptr(), value) };
    }
}
