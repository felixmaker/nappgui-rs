//! Global GUI services. Call on the GUI thread inside an initialized application.
use crate::draw_2d::{Color, Rect2D, Size2D};
use std::{
    cell::RefCell,
    ffi::{CStr, CString},
    rc::Rc,
};

/// Device category reported by the GUI backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuiDevice {
    /// Desktop computer.
    Desktop,
    /// Phone.
    Phone,
    /// Tablet.
    Tablet,
    /// Future device value.
    Other(i32),
}
/// Owned notification data; destroyed objects are represented by identities only.
#[derive(Debug, Clone)]
pub enum GuiNotification {
    /// Active resource language changed.
    Language(String),
    /// A native window was destroyed; its address must not be dereferenced.
    WindowDestroyed(usize),
    /// A native menu was destroyed; its address must not be dereferenced.
    MenuDestroyed(usize),
    /// Future notification kind.
    Other(u32),
}
type Handler = Rc<dyn Fn()>;
type NotifyHandler = Rc<dyn Fn(&GuiNotification)>;
thread_local! {
    static THEME: RefCell<Option<Handler>> = const { RefCell::new(None) };
    static IDLE: RefCell<Option<Handler>> = const { RefCell::new(None) };
    static NOTIFY: RefCell<Option<NotifyHandler>> = const { RefCell::new(None) };
}
extern "C" fn on_theme(_: *mut std::ffi::c_void, _: *mut nappgui_sys::Event) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if let Some(f) = THEME.with_borrow(Clone::clone) {
            f();
        }
    }));
}
extern "C" fn on_idle(_: *mut std::ffi::c_void, _: *mut nappgui_sys::Event) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if let Some(f) = IDLE.with_borrow(Clone::clone) {
            f();
        }
    }));
}
extern "C" fn on_notify(_: *mut std::ffi::c_void, e: *mut nappgui_sys::Event) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let value = unsafe {
            match nappgui_sys::event_type(e) {
                1 => {
                    let p = nappgui_sys::event_params_imp(e, c"char_t".as_ptr());
                    let lang = if p.is_null() {
                        String::new()
                    } else {
                        CStr::from_ptr(p.cast()).to_string_lossy().into_owned()
                    };
                    GuiNotification::Language(lang)
                }
                2 => {
                    let id = nappgui_sys::event_params_imp(e, c"Window".as_ptr()) as usize;
                    crate::gui::global_object_remove(id);
                    GuiNotification::WindowDestroyed(id)
                }
                3 => {
                    let id = nappgui_sys::event_params_imp(e, c"Menu".as_ptr()) as usize;
                    crate::gui::global_object_remove(id);
                    GuiNotification::MenuDestroyed(id)
                }
                n => GuiNotification::Other(n),
            }
        };
        if let Some(f) = NOTIFY.with_borrow(Clone::clone) {
            f(&value);
        }
    }));
}
/// Initialize the GUI library (gui_start). OSApp does this automatically.
///
/// # Safety
/// Call on the GUI thread, balance with gui_finish, and obey the native
/// initialization order. Do not conflict with OSApp-managed initialization.
pub unsafe fn gui_start() {
    unsafe { nappgui_sys::gui_start() }
}
/// Finish a manually initialized GUI library (gui_finish).
///
/// # Safety
/// All GUI objects and borrowed SDK resources must be released first. This must
/// balance gui_start on the same thread, outside OSApp-managed lifetime.
pub unsafe fn gui_finish() {
    unsafe { nappgui_sys::gui_finish() }
    THEME.with_borrow_mut(|v| *v = None);
    IDLE.with_borrow_mut(|v| *v = None);
    NOTIFY.with_borrow_mut(|v| *v = None);
}
/// Enable DPI awareness before creating windows (gui_dpi_aware).
pub fn gui_dpi_aware(aware: bool) {
    unsafe { nappgui_sys::gui_dpi_aware(aware as _) }
}
/// Whether the system theme is dark (gui_dark_mode).
pub fn gui_dark_mode() -> bool {
    unsafe { nappgui_sys::gui_dark_mode() != 0 }
}
/// Choose the theme-appropriate color (gui_alt_color).
pub fn gui_alt_color(light: Color, dark: Color) -> Color {
    Color::new(unsafe { nappgui_sys::gui_alt_color(light.inner, dark.inner) })
}
/// Current device category (gui_device).
pub fn gui_device() -> GuiDevice {
    match unsafe { nappgui_sys::gui_device() } {
        1 => GuiDevice::Desktop,
        2 => GuiDevice::Phone,
        3 => GuiDevice::Tablet,
        n => GuiDevice::Other(n as _),
    }
}
/// Screen resolution (gui_resolution).
pub fn gui_resolution() -> Size2D {
    let s = unsafe { nappgui_sys::gui_resolution() };
    Size2D {
        width: s.width,
        height: s.height,
    }
}
/// Usable desktop area (gui_workarea).
pub fn gui_workarea() -> Rect2D {
    unsafe { std::mem::transmute(nappgui_sys::gui_workarea()) }
}
/// Refresh theme and/or scrollbars (gui_update).
pub fn gui_update(theme: bool, scrollers: bool) {
    unsafe { nappgui_sys::gui_update(theme as _, scrollers as _) }
}
/// Advance animations (gui_update_transitions).
pub fn gui_update_transitions(previous: f64, current: f64) {
    unsafe { nappgui_sys::gui_update_transitions(previous, current) }
}
/// Replace the theme-change handler (gui_OnThemeChanged).
pub fn set_on_theme_changed_handler<F: Fn() + 'static>(f: F) {
    THEME.with_borrow_mut(|v| *v = Some(Rc::new(f)));
    unsafe {
        nappgui_sys::gui_OnThemeChanged(nappgui_sys::listener_imp(
            std::ptr::null_mut(),
            Some(on_theme),
        ))
    }
}
/// Replace the idle handler (gui_OnIdle).
pub fn set_on_idle_handler<F: Fn() + 'static>(f: F) {
    IDLE.with_borrow_mut(|v| *v = Some(Rc::new(f)));
    unsafe {
        nappgui_sys::gui_OnIdle(nappgui_sys::listener_imp(
            std::ptr::null_mut(),
            Some(on_idle),
        ))
    }
}
/// Replace the notification handler (gui_OnNotification) in a manually hosted GUI.
///
/// # Safety
/// Do not replace OSApp's internal notification listener. Use only in a manually
/// hosted GUI where this application owns the native notification hook.
pub unsafe fn set_on_notification_handler<F: Fn(&GuiNotification) + 'static>(f: F) {
    NOTIFY.with_borrow_mut(|v| *v = Some(Rc::new(f)));
    unsafe {
        nappgui_sys::gui_OnNotification(nappgui_sys::listener_imp(
            std::ptr::null_mut(),
            Some(on_notify),
        ))
    }
}
/// Detach all three Rust-installed global callbacks.
pub fn clear_global_handlers() {
    unsafe {
        nappgui_sys::gui_OnThemeChanged(std::ptr::null_mut());
        nappgui_sys::gui_OnIdle(std::ptr::null_mut());
        if NOTIFY.with_borrow(|v| v.is_some()) {
            nappgui_sys::gui_OnNotification(std::ptr::null_mut());
        }
    }
    THEME.with_borrow_mut(|v| *v = None);
    IDLE.with_borrow_mut(|v| *v = None);
    NOTIFY.with_borrow_mut(|v| *v = None);
}
/// Parameters for the SDK information dialog (gui_info_window).
pub struct GuiInfo<'a> {
    /// Use the fatal-error icon.
    pub fatal: bool,
    /// Main message.
    pub message: &'a str,
    /// Caption.
    pub caption: &'a str,
    /// Detailed explanation.
    pub detail: &'a str,
    /// Source filename.
    pub file: &'a str,
    /// Source line number.
    pub line: u32,
}
/// Show the SDK information dialog and return the pressed button index.
pub fn gui_info_window(info: &GuiInfo<'_>, buttons: &[&str], default: u32) -> u32 {
    assert!(!buttons.is_empty() && (default as usize) < buttons.len());
    let labels: Vec<CString> = buttons.iter().map(|s| CString::new(*s).unwrap()).collect();

    let msg = CString::new(info.message).unwrap();
    let caption = CString::new(info.caption).unwrap();
    let detail = CString::new(info.detail).unwrap();
    let file = CString::new(info.file).unwrap();
    let strings: Vec<*mut nappgui_sys::String> = labels
        .iter()
        .map(|s| unsafe { nappgui_sys::str_c(s.as_ptr()) })
        .collect();
    unsafe {
        let mut array = nappgui_sys::array_create(
            std::mem::size_of::<*mut nappgui_sys::String>() as u16,
            c"ArrPt::String".as_ptr(),
        );
        for s in &strings {
            *(nappgui_sys::array_insert(array, u32::MAX, 1) as *mut *mut nappgui_sys::String) = *s;
        }
        let result = nappgui_sys::gui_info_window(
            info.fatal as _,
            msg.as_ptr(),
            caption.as_ptr(),
            detail.as_ptr(),
            file.as_ptr(),
            info.line,
            array.cast(),
            default,
        );
        nappgui_sys::array_destroy_ptr(&mut array, None, c"ArrPt::String".as_ptr());
        for mut s in strings {
            nappgui_sys::str_destroy(&mut s);
        }
        result
    }
}

/// Get the current label theme color (gui_label_color).
pub fn gui_label_color() -> Color {
    Color::new(unsafe { nappgui_sys::gui_label_color() })
}

/// Get the current view theme color (gui_view_color).
pub fn gui_view_color() -> Color {
    Color::new(unsafe { nappgui_sys::gui_view_color() })
}

/// Get the current line theme color (gui_line_color).
pub fn gui_line_color() -> Color {
    Color::new(unsafe { nappgui_sys::gui_line_color() })
}

/// Get the current link theme color (gui_link_color).
pub fn gui_link_color() -> Color {
    Color::new(unsafe { nappgui_sys::gui_link_color() })
}

/// Get the current border theme color (`gui_border_color`).
pub fn gui_border_color() -> Color {
    Color::new(unsafe { nappgui_sys::gui_border_color() })
}

/// Get the current system accent color (`gui_accent_color`).
pub fn gui_accent_color() -> Color {
    Color::new(unsafe { nappgui_sys::gui_accent_color() })
}
