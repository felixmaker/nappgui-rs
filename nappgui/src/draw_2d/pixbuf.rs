use nappgui_sys::{
    pixbuf_cdata, pixbuf_convert, pixbuf_copy, pixbuf_create, pixbuf_data, pixbuf_destroy,
    pixbuf_dsize, pixbuf_format, pixbuf_format_bpp, pixbuf_get, pixbuf_height, pixbuf_set,
    pixbuf_size, pixbuf_trim, pixbuf_width,
};

use crate::types::PixFormat;

use super::Palette;

/// Pixbuf
pub struct PixBuf {
    pub(crate) inner: *mut nappgui_sys::Pixbuf,
}

impl PixBuf {
    pub(crate) fn new(ptr: *mut nappgui_sys::Pixbuf) -> Self {
        if ptr.is_null() {
            panic!("ptr is null");
        }
        Self { inner: ptr }
    }

    /// Create a new pixel buffer.
    ///
    /// # Panics
    /// Panics if `format` is `PixFormat::Image` (`ekFIMAGE`), which is not a valid pixel buffer format.
    pub fn create(width: u32, height: u32, format: PixFormat) -> Self {
        assert!(
            format != PixFormat::Image,
            "PixBuf::create does not support PixFormat::Image"
        );
        let pixbuf = unsafe { pixbuf_create(width, height, format as _) };
        Self::new(pixbuf)
    }

    /// Crop a pixel buffer.
    ///
    /// # Panics
    /// Panics if the requested rectangle lies outside the buffer bounds.
    pub fn trim(&self, x: u32, y: u32, width: u32, height: u32) -> Self {
        assert!(
            x.checked_add(width).is_some_and(|end| end <= self.width())
                && y.checked_add(height).is_some_and(|end| end <= self.height()),
            "PixBuf::trim rectangle ({}, {}, {}x{}) out of bounds ({}x{})",
            x,
            y,
            width,
            height,
            self.width(),
            self.height()
        );
        let pixbuf = unsafe { pixbuf_trim(self.inner, x, y, width, height) };
        Self::new(pixbuf)
    }

    /// Change the format of a buffer pixel.
    pub fn convert(&self, palette: &Palette, oformat: PixFormat) -> Self {
        let pixbuf = unsafe { pixbuf_convert(self.inner, palette.inner, oformat as _) };
        Self::new(pixbuf)
    }

    /// Get the pixel format.
    pub fn format(&self) -> PixFormat {
        let result = unsafe { pixbuf_format(self.inner) };
        PixFormat::try_from(result).unwrap()
    }

    /// Get the width of the buffer.
    pub fn width(&self) -> u32 {
        unsafe { pixbuf_width(self.inner) }
    }

    /// Get the height of the buffer.       
    pub fn height(&self) -> u32 {
        unsafe { pixbuf_height(self.inner) }
    }

    /// Get the buffer size (in pixels).
    pub fn size(&self) -> u32 {
        unsafe { pixbuf_size(self.inner) }
    }

    /// Gets the buffer size (in bytes).
    pub fn dsize(&self) -> u32 {
        unsafe { pixbuf_dsize(self.inner) }
    }

    /// Gets a read-only pointer to the contents of the buffer.
    ///
    /// # Remarks
    /// Correctly manipulating the buffer requires knowing the Pixel formats and sometimes using the
    /// operators at the bit level. Use pixbuf_get to correctly read a pixel.
    pub fn cdata(&self) -> *const u8 {
        unsafe { pixbuf_cdata(self.inner) }
    }

    /// Gets a pointer to the contents of the buffer.
    ///
    /// # Remarks
    /// Correctly manipulating the buffer requires knowing the Pixel formats and sometimes using the
    /// operators at the bit level. Use pixbuf_get to correctly read a pixel.
    pub fn data(&mut self) -> *mut u8 {
        unsafe { pixbuf_data(self.inner) }
    }

    /// Gets bits per pixel based on format.
    pub fn format_bpp(format: PixFormat) -> u32 {
        unsafe { pixbuf_format_bpp(format as _) }
    }

    /// Get the value of a pixel.
    ///
    /// # Note
    /// Upstream NAppGUI `pixbuf.c` (`i_get4`) currently masks `Index4` pixels with `& 7`
    /// instead of `& 15`, dropping bit 3.
    pub fn get(&self, x: u32, y: u32) -> u32 {
        assert!(
            x < self.width() && y < self.height(),
            "PixBuf::get ({}, {}) out of bounds ({}x{})",
            x,
            y,
            self.width(),
            self.height()
        );
        unsafe { pixbuf_get(self.inner, x, y) }
    }

    /// Sets the value of a pixel.
    pub fn set(&mut self, x: u32, y: u32, value: u32) {
        assert!(
            x < self.width() && y < self.height(),
            "PixBuf::set ({}, {}) out of bounds ({}x{})",
            x,
            y,
            self.width(),
            self.height()
        );
        unsafe { pixbuf_set(self.inner, x, y, value) }
    }
}

impl Clone for PixBuf {
    fn clone(&self) -> Self {
        let pixbuf = unsafe { pixbuf_copy(self.inner) };
        Self::new(pixbuf)
    }
}

impl Drop for PixBuf {
    fn drop(&mut self) {
        unsafe {
            pixbuf_destroy(&mut self.inner);
        }
    }
}
