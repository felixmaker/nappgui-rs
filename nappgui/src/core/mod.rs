//! Core non-graphical utilities wrapping NAppGUI's `core` library.
//!
//! Official docs: <https://nappgui.com/en/core/core.html>.

pub(crate) mod date;
pub(crate) mod event;
pub(crate) mod mask;
pub(crate) mod regex;
pub(crate) mod respack;
pub(crate) mod stream;
pub(crate) mod string;

/// Data binding (`dbind`) support for registering Rust structs, enums, and aliases
/// so they can be synchronized with NAppGUI layouts and controls.
///
/// Official docs: <https://nappgui.com/en/core/dbind.html>.
pub(crate) mod dbind;

pub use {
    date::Date,
    dbind::*,
    event::{Event, NappGUIEventParams},
    mask::Mask,
    regex::RegEx,
    respack::*,
    stream::Stream,
    string::NappguiString,
};

mod keybuf;
pub use keybuf::KeyBuffer;
