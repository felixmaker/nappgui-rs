/// Package of resources that will be loaded together. Use ResId to access a specific resource. Resources.
pub struct ResPack {
    pub(crate) inner: *mut nappgui_sys::ResPack,
    pub(crate) len: usize,
}

impl ResPack {
    /// Returns the inner pointer of the resource package.
    pub fn as_ptr(&self) -> *mut nappgui_sys::ResPack {
        self.inner
    }

    /// Creates a embedded resource package.
    pub fn new_embedded(name: &str) -> Self {
        let name = std::ffi::CString::new(name).unwrap();
        let pack = unsafe { nappgui_sys::respack_embedded(name.as_ptr()) };
        Self {
            inner: pack,
            len: 0,
        }
    }

    /// Add a message to the resource package.
    ///
    /// # Safety / Lifetime
    /// NAppGUI's `respack_add_msg` stores the raw C string pointer without copying.
    /// To prevent use-after-free, the converted `CString` is leaked for the lifetime
    /// of the process (matching NAppGUI's embedded static resource model).
    pub fn add_message(&mut self, message: &str) -> usize {
        let message = std::ffi::CString::new(message).unwrap();
        let ptr = message.into_raw();
        unsafe { nappgui_sys::respack_add_msg(self.as_ptr(), ptr) }
        let id = self.len;
        self.len += 1;
        id
    }

    /// Add a static byte array to the resource package. Used for embedding images.
    ///
    /// Requires `&'static [u8]` because NAppGUI's `respack_add_cdata` stores the raw
    /// pointer without copying.
    pub fn add_bytes(&mut self, bytes: &'static [u8]) -> usize {
        let len = u32::try_from(bytes.len()).expect("resource bytes exceed u32::MAX");
        unsafe { nappgui_sys::respack_add_cdata(self.as_ptr(), 1, bytes.as_ptr(), len) }
        let id = self.len;
        self.len += 1;
        id
    }

    /// Add a static file byte array to the resource package. Used for other files.
    ///
    /// Requires `&'static [u8]` because NAppGUI's `respack_add_cdata` stores the raw
    /// pointer without copying.
    pub fn add_file(&mut self, bytes: &'static [u8]) -> usize {
        let len = u32::try_from(bytes.len()).expect("resource file exceeds u32::MAX");
        unsafe { nappgui_sys::respack_add_cdata(self.as_ptr(), 2, bytes.as_ptr(), len) }
        let id = self.len;
        self.len += 1;
        id
    }
}

#[doc(hidden)]
/// Used for macros to generate code only depending on nappgui
pub type ResPackPtr = *mut nappgui_sys::ResPack;
