//! Desktop application lifecycle and message loop entry point wrapping NAppGUI's `osapp` library.
//!
//! Official docs: <https://nappgui.com/en/osapp/osapp.html>.

use std::ffi::{c_void, CString};

use nappgui_sys::{osapp_finish, osapp_open_url, osmain_imp};

use crate::gui::{Menu, MenuInner, Window, WindowInner, GLOBAL_OBJECTS};

/// Application lifecycle handler passed to [`osmain`].
pub trait AppHandler {
    /// Create the application. Controls should be created in this function.
    fn create() -> Self;
    /// Destroy the application.
    fn destroy(&mut self) {}
    /// Update the application.
    fn update(&mut self, _prtime: f64, _ctime: f64) {}
}

/// Start a desktop application.
pub fn osmain<T>()
where
    T: AppHandler,
{
    extern "C" fn on_create<T>() -> *mut c_void
    where
        T: AppHandler,
    {
        let app = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let app = T::create();
            Box::into_raw(Box::new(app)) as *mut c_void
        }));

        match app {
            Ok(app) => app,
            Err(_) => {
                std::process::exit(1) // Quit the application if create fails.
            }
        }
    }

    extern "C" fn on_destory<T>(obj: *mut *mut c_void)
    where
        T: AppHandler,
    {
        let app = unsafe { *obj as *mut T };
        if app.is_null() {
            return;
        }
        unsafe { *obj = std::ptr::null_mut() };

        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut app = unsafe { Box::from_raw(app) };
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                app.destroy();
            }));
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                drop(app);
            }));
        }));

        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (windows, menus) = GLOBAL_OBJECTS.with_borrow(|objs| {
                let mut windows = Vec::new();
                let mut menus = Vec::new();
                for (_, obj) in objs {
                    if let Some(window) = obj.downcast_ref::<WindowInner>() {
                        windows.push(Window(window.ptr.get() as _, std::marker::PhantomData));
                    }
                    if let Some(menu) = obj.downcast_ref::<MenuInner>() {
                        menus.push(Menu(menu.ptr.get() as _, std::marker::PhantomData));
                    }
                }
                (windows, menus)
            });
            for window in windows {
                window.destroy();
            }
            for menu in menus {
                menu.destroy();
            }
            GLOBAL_OBJECTS.with_borrow_mut(|objs| objs.clear());
        }));
    }

    extern "C" fn on_update<T>(obj: *mut c_void, prtime: f64, ctime: f64)
    where
        T: AppHandler,
    {
        let app = obj as *mut T;
        if app.is_null() {
            return;
        }
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
            (*app).update(prtime, ctime);
        }));
    }

    unsafe {
        osmain_imp(
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0.0,
            Some(on_create::<T>),
            Some(on_update::<T>),
            Some(on_destory::<T>),
            std::ptr::null(),
        )
    }
}

/// End a desktop application, stopping the message loop and triggering destruction (`osapp_finish`).
///
/// Always returns `true` (the underlying C function `osapp_finish` returns `void`).
pub fn finish() -> bool {
    unsafe {
        osapp_finish();
    }
    true
}

/// Open an Internet address using the default operating system browser.
pub fn open_url(url: &str) {
    let url = CString::new(url).unwrap();
    unsafe {
        osapp_open_url(url.as_ptr());
    }
}
