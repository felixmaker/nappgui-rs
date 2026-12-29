use nappgui_sys::{regex_create, regex_destroy, regex_match, regex_search};

use crate::types::RegExError;

/// Regular expressions define a text pattern that can be used to find or compare strings.
///
/// See official documentation: <https://www.nappgui.com/en/core/regex.html>.
pub struct RegEx {
    pub(crate) inner: *mut nappgui_sys::RegEx,
}

impl RegEx {
    pub(crate) fn new(ptr: *mut nappgui_sys::RegEx) -> Self {
        if ptr.is_null() {
            panic!("ptr is null");
        }
        Self { inner: ptr }
    }

    /// Creates a regular expression from a pattern (`regex_create`).
    ///
    /// Panics if the pattern is invalid or contains an interior NUL byte.
    /// Use [`RegEx::try_create`] to inspect compilation errors.
    pub fn create(pattern: &str) -> Self {
        match Self::try_create(pattern) {
            Ok(regex) => regex,
            Err((err, pos)) => panic!("invalid regex at position {pos}: {err:?}"),
        }
    }

    /// Creates a regular expression from a pattern, returning compilation error details
    /// (`regex_create`).
    ///
    /// On error, returns `Err((error, errpos))` where `errpos` is the byte offset in
    /// `pattern` where compilation failed.
    pub fn try_create(pattern: &str) -> Result<Self, (RegExError, u32)> {
        let pattern = std::ffi::CString::new(pattern).unwrap();
        let mut error = nappgui_sys::_rerror_t_ekROK;
        let mut errpos = 0u32;
        let regex = unsafe { regex_create(pattern.as_ptr(), &mut error, &mut errpos) };
        if regex.is_null() {
            let err = RegExError::try_from(error).unwrap_or(RegExError::Ok);
            Err((err, errpos))
        } else {
            Ok(Self::new(regex))
        }
    }

    /// Checks if the entire string matches the search pattern (`regex_match`).
    pub fn matches(&self, text: &str) -> bool {
        let text = std::ffi::CString::new(text).unwrap();
        unsafe { regex_match(self.inner, text.as_ptr()) != 0 }
    }

    /// Searches for the first match of the pattern inside `text` (`regex_search`).
    ///
    /// Returns `Some((pos, len))` if a match is found, or `None` otherwise.
    pub fn search(&self, text: &str) -> Option<(u32, u32)> {
        let text = std::ffi::CString::new(text).unwrap();
        let mut pos = 0u32;
        let mut len = 0u32;
        let found = unsafe { regex_search(self.inner, text.as_ptr(), &mut pos, &mut len) != 0 };
        found.then_some((pos, len))
    }
}

impl Drop for RegEx {
    fn drop(&mut self) {
        unsafe { regex_destroy(&mut self.inner) };
    }
}
