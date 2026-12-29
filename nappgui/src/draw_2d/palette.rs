use nappgui_sys::{
    palette_binary, palette_ccolors, palette_cga2, palette_colors, palette_create, palette_destroy,
    palette_ega4, palette_gray1, palette_gray2, palette_gray4, palette_rgb8,
    palette_size,
};

use super::Color;

/// A palette is nothing more than an indexed list of colors, usually related to Pixel Buffer.
/// Its main utility is to save space in the images representation, since each pixel is encoded by an index
/// of 1, 2, 4 or 8 bits instead of the real color where 24 or 32 bits are necessary. For this reason, it is
/// usual to have palettes of 2, 4, 16 or 256 colors.
pub struct Palette {
    pub(crate) inner: *mut nappgui_sys::Palette,
}

impl Palette {
    pub(crate) fn new(ptr: *mut nappgui_sys::Palette) -> Self {
        if ptr.is_null() {
            panic!("Palette is null");
        }
        Self { inner: ptr }
    }

    /// Create a palette.
    pub fn create(size: u32) -> Self {
        assert!(
            size <= u16::MAX as u32,
            "Palette size ({}) exceeds u16::MAX",
            size
        );
        Self::new(unsafe { palette_create(size) })
    }

    /// Create the 4-color (2-bit) palette of CGA cards.
    pub fn cga2(mode: bool, intense: bool) -> Self {
        Self::new(unsafe { palette_cga2(mode as _, intense as _) })
    }

    /// Create the default palette for EGA cards (16 colors, 4 bits).
    pub fn ega4() -> Self {
        Self::new(unsafe { palette_ega4() })
    }

    /// Create the default 8-bit RGB palette. Colors combine 8 tones of red, 8 green and 4 blue.
    pub fn rgb8() -> Self {
        Self::new(unsafe { palette_rgb8() })
    }

    /// Create a palette of 2 tones of gray (1 bit). Black (0) and white (1).
    pub fn gray1() -> Self {
        Self::new(unsafe { palette_gray1() })
    }

    /// Create a palette of 4 tones of gray (2 bit). Black (0), White (3).
    pub fn gray2() -> Self {
        Self::new(unsafe { palette_gray2() })
    }

    /// Create a palette of 16 tones of gray (4 bit). Black (0), White (15).
    pub fn gray4() -> Self {
        Self::new(unsafe { palette_gray4() })
    }

    /// Create a palette of 256 shades of gray (8 bit). Black (0), White (255).
    ///
    /// Built directly in Rust to work around an upstream bug in NAppGUI's
    /// `palette_gray8()` (`palette.c:188`) which allocates only 16 entries before
    /// writing 256.
    pub fn gray8() -> Self {
        let mut palette = Self::create(256);
        for (i, slot) in palette.colors().iter_mut().enumerate() {
            let v = i as u8;
            *slot = Color::rgb(v, v, v);
        }
        palette
    }

    /// Create a two-color palette.
    pub fn binary(zero: Color, one: Color) -> Self {
        Self::new(unsafe { palette_binary(zero.inner, one.inner) })
    }

    /// Returns the number of colors in the palette.
    pub fn size(&self) -> u32 {
        unsafe { palette_size(self.inner) }
    }

    /// Get the mutable color list.
    pub fn colors(&mut self) -> &mut [Color] {
        let size = self.size();
        let ptr = unsafe { palette_colors(self.inner) };
        unsafe { std::slice::from_raw_parts_mut(ptr as _, size as usize) }
    }

    /// Get the color list.
    pub fn ccolors(&self) -> &[Color] {
        let size = self.size();
        let ptr = unsafe { palette_ccolors(self.inner) };
        unsafe { std::slice::from_raw_parts(ptr as _, size as usize) }
    }
}

impl Drop for Palette {
    fn drop(&mut self) {
        unsafe { palette_destroy(&mut self.inner) };
    }
}
