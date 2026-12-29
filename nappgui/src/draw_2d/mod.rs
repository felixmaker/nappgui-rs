//! Two-dimensional graphics types and drawing APIs wrapping NAppGUI's `draw2d` library.
//!
//! Official docs: <https://nappgui.com/en/draw2d/draw2d.html>.

pub(crate) mod color;
pub(crate) mod dctx;
pub(crate) mod font;
pub(crate) mod image;
pub(crate) mod palette;
pub(crate) mod pixbuf;

pub use {color::Color, dctx::DCtx, font::Font, image::*, palette::Palette, pixbuf::PixBuf};

/// 2D point or vector (`V2Df`), in pixels or logical coordinates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Point2D {
    /// X coordinate.
    pub x: f32,
    /// Y coordinate.
    pub y: f32,
}

/// 2D affine transformation matrix (`T2Df`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Transformation2D {
    /// Transformed X basis vector.
    pub i: Point2D,
    /// Transformed Y basis vector.
    pub j: Point2D,
    /// Translation component.
    pub position: Point2D,
}

/// 2D size (`S2Df`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Size2D {
    /// Width.
    pub width: f32,
    /// Height.
    pub height: f32,
}

/// 2D axis-aligned rectangle (`R2Df`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rect2D {
    /// Top-left origin.
    pub position: Point2D,
    /// Rectangle dimensions.
    pub size: Size2D,
}
