use crate::types::KeyCode;
use std::{ffi::CStr, marker::PhantomData, rc::Rc};

/// Owned keyboard state shared with Views on the GUI thread.
pub struct KeyBuffer {
    inner: *mut nappgui_sys::KeyBuf,
    _thread: PhantomData<Rc<()>>,
}
impl KeyBuffer {
    /// Create an empty keyboard buffer.
    pub fn new() -> Self {
        Self {
            inner: unsafe { nappgui_sys::keybuf_create() },
            _thread: PhantomData,
        }
    }
    pub(crate) fn as_ptr(&self) -> *mut nappgui_sys::KeyBuf {
        self.inner
    }
    /// Record a pressed key.
    pub fn key_down(&self, key: KeyCode) {
        unsafe { nappgui_sys::keybuf_OnDown(self.inner, key as _) }
    }
    /// Record a released key.
    pub fn key_up(&self, key: KeyCode) {
        unsafe { nappgui_sys::keybuf_OnUp(self.inner, key as _) }
    }
    /// Clear pressed keys.
    pub fn clear(&self) {
        unsafe { nappgui_sys::keybuf_clear(self.inner) }
    }
    /// Test whether a key is pressed.
    pub fn is_pressed(&self, key: KeyCode) -> bool {
        unsafe { nappgui_sys::keybuf_pressed(self.inner, key as _) != 0 }
    }
    /// Get the SDK name of a key.
    pub fn key_name(key: KeyCode) -> String {
        unsafe { CStr::from_ptr(nappgui_sys::keybuf_str(key as _)) }
            .to_string_lossy()
            .into_owned()
    }
}
impl Default for KeyBuffer {
    fn default() -> Self {
        Self::new()
    }
}
impl Drop for KeyBuffer {
    fn drop(&mut self) {
        unsafe { nappgui_sys::keybuf_destroy(&mut self.inner) }
    }
}
