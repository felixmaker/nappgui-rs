use nappgui_sys::{
    dctx_bitmap, dctx_image, draw_antialias, draw_clear, draw_matrix_cartesianf, draw_matrixf,
    image_destroy,
};

use crate::types::PixFormat;

use super::{Color, Image, Transformation2D};

/// Drawing context.
pub struct DCtx {
    pub(crate) inner: *mut nappgui_sys::DCtx,
    owned: bool,
}

impl DCtx {
    pub(crate) fn new(ptr: *mut nappgui_sys::DCtx) -> Self {
        if ptr.is_null() {
            panic!("DCtx is NULL");
        }
        Self {
            inner: ptr,
            owned: false,
        }
    }

    /// Create a memory context, in order to generate an image.
    ///
    /// # Remark
    /// When finished drawing, call [`DCtx::image`] to obtain the picture. If the
    /// context is dropped without calling `image()`, the backing bitmap is released.
    pub fn bitmap(width: u32, height: u32, format: PixFormat) -> Self {
        let ptr = unsafe { dctx_bitmap(width, height, format as _) };
        if ptr.is_null() {
            panic!("DCtx is NULL");
        }
        Self {
            inner: ptr,
            owned: true,
        }
    }

    /// Get the result image after drawing in a context created with [`DCtx::bitmap`].
    ///
    /// # Panics
    /// Panics if called on a framework-borrowed context (e.g. from `DrawEvent`).
    pub fn image(mut self) -> Image {
        assert!(
            self.owned,
            "DCtx::image can only be called on an owned context created by DCtx::bitmap"
        );
        self.owned = false;
        let ptr = unsafe { dctx_image(&mut self.inner) };
        unsafe { Image::from_raw(ptr) }
    }

    /// Clears the entire context area, using a solid color.
    pub fn clear(&self, color: Color) {
        unsafe { draw_clear(self.inner, color.inner) }
    }

    /// Set the context reference system (affine transformation).
    ///
    /// # Remark
    /// The origin of coordinates is in the upper left corner. The Y axis increases down.
    pub fn matrix(&self, t2d: &Transformation2D) {
        unsafe {
            draw_matrixf(self.inner, t2d as *const _ as _);
        }
    }

    /// Set the reference system in Cartesian coordinates.
    pub fn matrix_cartesian(&self, t2d: &Transformation2D) {
        unsafe {
            draw_matrix_cartesianf(self.inner, t2d as *const _ as _);
        }
    }

    /// Enable or disable antialiasing.
    ///
    /// # Remark
    /// The antialias can change in each primitive. It is not necessary to establish a policy
    /// for the whole drawing. See Antialiasing.
    pub fn antialias(&self, enable: bool) {
        unsafe {
            draw_antialias(self.inner, enable as _);
        }
    }
}

impl Drop for DCtx {
    fn drop(&mut self) {
        if self.owned && !self.inner.is_null() {
            let mut img = unsafe { dctx_image(&mut self.inner) };
            if !img.is_null() {
                unsafe { image_destroy(&mut img) };
            }
        }
    }
}
