#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

/// Core non-graphical utilities (dates, data binding, events, keyboard buffers,
/// input masks, regular expressions, resource packs, streams, and strings).
///
/// Official docs: <https://nappgui.com/en/core/core.html>.
pub mod core;
/// Two-dimensional vector graphics primitives, colors, fonts, images, palettes,
/// pixel buffers, and drawing contexts.
///
/// Official docs: <https://nappgui.com/en/draw2d/draw2d.html>.
pub mod draw_2d;
/// Graphical user interface controls, layouts, panels, menus, windows, events,
/// and global GUI utilities for desktop applications.
///
/// Official docs: <https://nappgui.com/en/gui/gui.html>.
pub mod gui;
/// Desktop application lifecycle and message loop entry point (`osmain`).
///
/// Official docs: <https://nappgui.com/en/osapp/osapp.html>.
pub mod osapp;

/// Error types returned by `nappgui` wrappers.
pub mod error;
/// Common enumerations and bitflags wrapping NAppGUI C types.
pub mod types;
/// HTTP/HTTPS client and cookie helpers wrapping the INet library.
///
/// Official docs: <https://nappgui.com/en/inet/inet.html>.
pub mod inet;

/// Convenient re-exports of commonly used types, traits, enums, and macros.
pub mod prelude {
    pub use crate::core::*;
    pub use crate::draw_2d::*;
    pub use crate::error::*;
    pub use crate::gui::*;
    pub use crate::gui::event::*;
    pub use crate::types::*;
    pub use nappgui_macros::include_resource;
    pub use nappgui_macros::ui as nappgui_ui;
}

/// Compile-time macro for embedding a NAppGUI resource directory (`.msg` strings, images, and raw files).
pub use nappgui_macros::include_resource;
/// Compile-time macro for building NAppGUI windows, panels, layouts, menus, and controls from XML.
pub use nappgui_macros::ui as nappgui_ui;
