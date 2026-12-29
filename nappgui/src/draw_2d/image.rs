use nappgui_sys::{
    codec_t, image_codec, image_destroy, image_format, image_frame_length, image_from_data, image_from_file,
    image_from_pixbuf, image_from_pixels, image_get_codec, image_height, image_num_frames, image_pixels, image_rotate,
    image_scale, image_to_file, image_trim, image_width, pixformat_t,
};

use super::{color::Color, palette::Palette, pixbuf::PixBuf};

/// The image type.
#[repr(transparent)]
pub struct Image(*mut nappgui_sys::Image);

impl Clone for Image {
    fn clone(&self) -> Self {
        let image = unsafe { nappgui_sys::image_copy(self.as_ptr() as *const _) };
        unsafe { Self::from_raw(image) }
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { image_destroy(&mut self.0) }
        }
    }
}

/// The image trait.
impl Image {
    pub(crate) unsafe fn from_raw(ptr: *mut nappgui_sys::Image) -> Self {
        assert!(!ptr.is_null());
        Self(ptr)
    }

    /// Create a cloned image from pointer.
    pub(crate) unsafe fn from_raw_cloned(ptr: *const nappgui_sys::Image) -> Self {
        assert!(!ptr.is_null());
        let image = unsafe { nappgui_sys::image_copy(ptr) };
        Self(image)
    }

    pub(crate) fn as_ptr(&self) -> *mut nappgui_sys::Image {
        self.0
    }

    /// Create an image from an array of pixels.
    ///
    /// For indexed formats, pass `palette: Some(&colors)`; for non-indexed formats
    /// pass `palette: None`.
    pub fn from_pixels(
        width: u32,
        height: u32,
        format: pixformat_t,
        data: &[u8],
        palette: Option<&[Color]>,
    ) -> Self {
        assert_ne!(
            format,
            nappgui_sys::_pixformat_t_ekFIMAGE,
            "Image::from_pixels does not accept ekFIMAGE"
        );
        let bpp = unsafe { nappgui_sys::pixbuf_format_bpp(format) } as usize;
        let pixels = (width as usize)
            .checked_mul(height as usize)
            .expect("image dimensions overflow");
        let required_bytes = pixels
            .checked_mul(bpp)
            .expect("image byte size overflow")
            .div_ceil(8);
        assert!(
            data.len() >= required_bytes,
            "Image::from_pixels data len ({}) is smaller than required ({})",
            data.len(),
            required_bytes
        );
        let (pal_ptr, pal_len) = match palette {
            Some(colors) => {
                let len = u32::try_from(colors.len()).expect("palette size exceeds u32::MAX");
                (colors.as_ptr().cast::<nappgui_sys::color_t>(), len)
            }
            None => (std::ptr::null(), 0),
        };
        let image =
            unsafe { image_from_pixels(width, height, format, data.as_ptr(), pal_ptr, pal_len) };
        unsafe { Image::from_raw(image) }
    }

    /// Create an image from a buffer pixel.
    pub fn from_pixbuf(pixbuf: &PixBuf, palette: &Palette) -> Self {
        let image = unsafe { image_from_pixbuf(pixbuf.inner, palette.inner) };
        unsafe { Image::from_raw(image) }
    }

    /// Create an image from a file on disk.
    pub fn from_file(path: &str) -> Option<Self> {
        let path = std::ffi::CString::new(path).unwrap();
        let mut error = nappgui_sys::_ferror_t_ekFUNDEF;
        let image = unsafe { image_from_file(path.as_ptr(), &mut error) };
        if image.is_null() {
            None
        } else {
            Some(unsafe { Image::from_raw(image) })
        }
    }

    /// Create an image from a buffer containing the encoded data.
    ///
    /// Returns `None` if `data` is empty, exceeds `u32::MAX`, or cannot be decoded.
    pub fn from_data(data: &[u8]) -> Option<Self> {
        if data.is_empty() {
            return None;
        }
        let size = u32::try_from(data.len()).ok()?;
        let image = unsafe { image_from_data(data.as_ptr(), size) };
        if image.is_null() {
            None
        } else {
            Some(unsafe { Image::from_raw(image) })
        }
    }

    /// Save an image to disk, using the codec associated with it
    pub fn to_file(&self, path: &str) -> bool {
        let path = std::ffi::CString::new(path).unwrap();
        unsafe { image_to_file(self.as_ptr(), path.as_ptr(), std::ptr::null_mut()) != 0 }
    }

    /// Get the pixel format of the image.
    pub fn format(&self) -> pixformat_t {
        unsafe { image_format(self.as_ptr()) }
    }

    /// Get the width of the image in pixels.
    pub fn width(&self) -> u32 {
        unsafe { image_width(self.as_ptr()) }
    }

    /// Get the height of the image in pixels.
    pub fn height(&self) -> u32 {
        unsafe { image_height(self.as_ptr()) }
    }

    /// Get a buffer with the pixels that make up the decoded image.
    ///
    /// # Remarks
    /// If in pixformat we indicate ekFIMAGE it will return the buffer with the original format of the image.
    /// We can indicate ekRGB24, ekRGBA32 or ekGRAY8 if we need a specific format. Cannot use indexed formats.
    pub fn pixels(&self, format: pixformat_t) -> PixBuf {
        let pixbuf = unsafe { image_pixels(self.as_ptr(), format) };
        PixBuf::new(pixbuf)
    }

    /// Change the default codec associated with the image (`image_codec`).
    ///
    /// Note: NAppGUI mutates the image's internal codec field in place even though this
    /// wrapper takes `&self`. The change takes effect the next time the image is saved or written.
    pub fn codec(&self, codec: codec_t) -> bool {
        unsafe { image_codec(self.as_ptr(), codec) != 0 }
    }

    /// Get the codec associated with the image.
    pub fn get_codec(&self) -> codec_t {
        unsafe { image_get_codec(self.as_ptr()) }
    }

    /// Get the number of sequences in animated images.
    ///
    /// # Remarks
    /// Only the gif format supports animations. For the rest 1 will always be returned.
    pub fn num_frames(&self) -> u32 {
        unsafe { image_num_frames(self.as_ptr()) }
    }

    /// Get the time of an animation sequence.
    ///
    /// Returns `None` for non-animated images (`num_frames() <= 1`) or if `index >= num_frames()`.
    pub fn frame_length(&self, index: u32) -> Option<f32> {
        let n = self.num_frames();
        if n <= 1 || index >= n {
            return None;
        }
        Some(unsafe { image_frame_length(self.as_ptr(), index) })
    }

    /// Create an image by cropping another image.
    pub fn trim(&self, x: u32, y: u32, width: u32, height: u32) -> Self {
        let image = unsafe { image_trim(self.as_ptr(), x, y, width, height) };
        unsafe { Image::from_raw(image) }
    }

    /// Create a new image by rotating an existing one.
    pub fn rotate(&self, angle: f32, nsize: bool, background: Color) -> Self {
        let image = unsafe { image_rotate(self.as_ptr(), angle, nsize as _, background.inner, std::ptr::null_mut()) };
        unsafe { Image::from_raw(image) }
    }

    /// Create a copy of the image, with a new size.
    pub fn scale(&self, width: u32, height: u32) -> Self {
        let image = unsafe { image_scale(self.as_ptr(), width, height) };
        unsafe { Image::from_raw(image) }
    }
}
