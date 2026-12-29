use std::rc::Rc;

use nappgui_sys::{webview_OnFocus, webview_back, webview_create, webview_forward, webview_navigate, webview_size};

use crate::gui::{Callback, define_object, listener};

#[derive(Default)]
pub(crate) struct WebViewProps {
    on_focus: Callback<bool>,
}

define_object!(WebView, WebViewInner, WebView, WebViewProps);

impl WebView {
    /// Creates an embedded browser control (`webview_create`).
    ///
    /// Uses WebView2 on Windows (MSVC), `WKWebView` on macOS, and dynamically loads
    /// WebKitGTK (`libwebkit2gtk-4.1.so.0` / `4.0.so.37` / `3.0.so.25`) on Linux.
    pub fn new() -> Self {
        unsafe { Self::from_raw(webview_create()) }
    }

    /// Sets the keyboard focus change handler (`webview_OnFocus`).
    pub fn set_on_focus_handler<F>(&self, handler: F)
    where
        F: Fn(&bool) + 'static,
    {
        self.inner(|inner| *inner.props.on_focus.borrow_mut() = Some(Rc::new(handler)));
        let listener = listener!(self.as_ptr(), WebViewInner, on_focus(bool));
        unsafe { webview_OnFocus(self.as_ptr(), listener) }
    }

    /// Sets the default size of the web view (`webview_size`).
    pub fn set_size(&self, width: f32, height: f32) {
        let size = nappgui_sys::S2Df { width, height };
        unsafe { webview_size(self.as_ptr(), size) }
    }

    /// Navigates to the specified URL (`webview_navigate`).
    pub fn navigate(&self, url: &str) {
        let url = std::ffi::CString::new(url).unwrap();
        unsafe { webview_navigate(self.as_ptr(), url.as_ptr()) }
    }

    /// Navigates back to the previous page in history (`webview_back`).
    pub fn back(&self) {
        unsafe { webview_back(self.as_ptr()) }
    }

    /// Navigates forward to the next page in history (`webview_forward`).
    pub fn forward(&self) {
        unsafe { webview_forward(self.as_ptr()) }
    }
}
