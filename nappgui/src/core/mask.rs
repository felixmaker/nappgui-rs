use std::ffi::{CStr, CString};

use nappgui_sys::{
    mask_copy, mask_destroy, mask_editable, mask_filter, mask_format, mask_is_number, mask_number,
    mask_number_format, mask_number_value, mask_picture,
};

const MASK_BUF_SIZE: usize = nappgui_sys::kTEXTFILTER_SIZE as usize;

/// A text mask defines the format of a text: which characters each position accepts,
/// which literals accompany it (`/`, `(`, `€`, ...), and how a number is represented
/// (decimals, separators, sign).
///
/// It is described with a string in the dBase/Clipper `PICTURE` language.
/// See official documentation: <https://www.nappgui.com/en/core/mask.html>.
///
/// # Remarks
/// Masks are immutable reference-counted objects. Cloning a `Mask` increments its
/// internal counter via `mask_copy`, and dropping destroys that handle via `mask_destroy`.
///
/// A mask only defines the syntax of the text, never its semantics (for example,
/// `"99/99/9999"` accepts `"31/02/2025"`).
pub struct Mask {
    pub(crate) inner: *mut nappgui_sys::Mask,
}

impl Mask {
    pub(crate) fn from_raw(ptr: *mut nappgui_sys::Mask) -> Self {
        assert!(!ptr.is_null(), "Mask pointer is null");
        Self { inner: ptr }
    }

    pub(crate) fn as_ptr(&self) -> *const nappgui_sys::Mask {
        self.inner
    }

    /// Creates a positional mask (`mask_picture`).
    ///
    /// Positional masks assign a character type to each position of the text:
    /// - `9`: Digit (`0-9`), mandatory.
    /// - `#`: Digit, sign (`+`, `-`) or space, optional.
    /// - `A`: Letter.
    /// - `N`: Letter or digit.
    /// - `X`: Any character, except the hole one.
    /// - `!`: Any character, except the hole one, converted to uppercase.
    /// - `\`: Escape: the next character is a literal.
    /// - Rest: Literal.
    ///
    /// The `@!` function at the beginning of the `PICTURE` converts all positions
    /// to uppercase (for example `"@! NNNNNN"`).
    ///
    /// # Parameters
    /// - `picture`: Template in `PICTURE` language.
    /// - `hole`: Hole character (Unicode code point). `'_'` is recommended.
    ///   It cannot be alphanumeric nor appear as a literal in the template.
    pub fn picture(picture: &str, hole: char) -> Self {
        let picture = CString::new(picture).unwrap();
        Self::from_raw(unsafe { mask_picture(picture.as_ptr(), hole as u32) })
    }

    /// Creates a numeric mask (`mask_number`).
    ///
    /// Numeric masks use the same `PICTURE` language interpreted as a number:
    /// - `9`, `#`: Digit position.
    /// - `.`: Decimal separator (at most one).
    /// - `,`: Thousands separator (only appears if there is a digit to its left).
    /// - `$`, `*`: Digit position filled with `$` or `*` when there is no digit.
    /// - `\`: Escape: the next character is a literal.
    /// - Rest: Literal prefix or suffix.
    ///
    /// Functions (separated from the template by a space) can be combined:
    /// - `@E`: European format (`.` and `,` swap roles).
    /// - `@Z`: Zero is shown blank (empty string).
    /// - `@(`: Negatives are shown in parentheses (`(12.50)`).
    /// - `@C`: Adds `" CR"` after non-zero positives.
    /// - `@X`: Adds `" DB"` after negatives (shown without `-`).
    /// - `@U`: Unsigned (only accepts positive numbers).
    pub fn number(picture: &str) -> Self {
        let picture = CString::new(picture).unwrap();
        Self::from_raw(unsafe { mask_number(picture.as_ptr()) })
    }

    /// Converts a text to its editable form (`mask_editable`).
    ///
    /// In positional masks, an empty text is converted into the template with all
    /// holes empty (e.g. `"__/__/____"`). In numeric masks, if the text is not a
    /// number it is copied unchanged (an empty text gives the empty string).
    pub fn editable(&self, text: &str) -> String {
        let text = CString::new(text).unwrap();
        let mut buf = vec![0 as std::ffi::c_char; MASK_BUF_SIZE];
        unsafe {
            mask_editable(self.inner, text.as_ptr(), buf.as_mut_ptr(), buf.len() as u32);
            CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned()
        }
    }

    /// Applies the mask after a user edit (`mask_filter`).
    ///
    /// The parameters `text`, `cpos`, `ndel`, `nins` and `back` match the values
    /// provided by [`TextEvent`](crate::gui::event::TextEvent) in `set_on_filter_handler`.
    ///
    /// Returns `(filtered_text, new_cursor_pos)`.
    pub fn filter(&self, text: &str, cpos: u32, ndel: u32, nins: u32, back: bool) -> (String, u32) {
        let text = CString::new(text).unwrap();
        let mut buf = vec![0 as std::ffi::c_char; MASK_BUF_SIZE];
        let new_cpos = unsafe {
            mask_filter(
                self.inner,
                text.as_ptr(),
                cpos,
                ndel,
                nins,
                back as _,
                buf.as_mut_ptr(),
                buf.len() as u32,
            )
        };
        let out = unsafe { CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned() };
        (out, new_cpos)
    }

    /// Formats a text according to the mask (`mask_format`).
    ///
    /// Returns `Some(formatted)` if the text could be formatted, or `None` otherwise.
    ///
    /// In positional masks, the text is accepted with or without literals
    /// (`"12/05/2024"` and `"12052024"` both produce `"12/05/2024"`). A text with
    /// empty holes is incomplete and returns `None`.
    ///
    /// In numeric masks, both the editable and formatted forms are accepted, and
    /// `None` is returned if the text is not a number or does not fit in the mask.
    pub fn format(&self, text: &str) -> Option<String> {
        let text = CString::new(text).unwrap();
        let mut buf = vec![0 as std::ffi::c_char; MASK_BUF_SIZE];
        let ok = unsafe {
            mask_format(self.inner, text.as_ptr(), buf.as_mut_ptr(), buf.len() as u32) != 0
        };
        if ok {
            Some(unsafe { CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned() })
        } else {
            None
        }
    }

    /// Returns `true` if this is a numeric mask (`mask_is_number`).
    pub fn is_number(&self) -> bool {
        unsafe { mask_is_number(self.inner) != 0 }
    }

    /// Gets the numeric value of a text formatted with a numeric mask (`mask_number_value`).
    ///
    /// Accepts both the editable and formatted forms. Returns `Some(value)` rounded
    /// to the decimals of the mask, or `None` if this is not a numeric mask or the
    /// text is not a valid number.
    pub fn number_value(&self, text: &str) -> Option<f64> {
        if !self.is_number() {
            return None;
        }
        let text = CString::new(text).unwrap();
        let mut value = 0.0f64;
        let ok = unsafe { mask_number_value(self.inner, text.as_ptr(), &mut value) != 0 };
        ok.then_some(value)
    }

    /// Formats a numeric value using a numeric mask (`mask_number_format`).
    ///
    /// Returns `Some(formatted)` if this is a numeric mask and the number fits in the mask,
    /// or `None` otherwise (in C, the destination buffer is filled with `*` on overflow).
    pub fn number_format(&self, value: f64) -> Option<String> {
        if !self.is_number() {
            return None;
        }
        let mut buf = vec![0 as std::ffi::c_char; MASK_BUF_SIZE];
        let ok =
            unsafe { mask_number_format(self.inner, value, buf.as_mut_ptr(), buf.len() as u32) != 0 };
        if ok {
            Some(unsafe { CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned() })
        } else {
            None
        }
    }
}

impl Clone for Mask {
    fn clone(&self) -> Self {
        Self::from_raw(unsafe { mask_copy(self.inner) })
    }
}

impl Drop for Mask {
    fn drop(&mut self) {
        if !self.inner.is_null() {
            unsafe { mask_destroy(&mut self.inner) };
        }
    }
}
