use nappgui_sys::{
    comwin_color, comwin_open_file, comwin_save_file, comwin_select_dir, listener_imp,
    osapp_menubar, window_OnClose, window_OnMoved, window_OnResize, window_clear_hotkeys,
    window_client_size, window_client_to_screen, window_control_frame, window_create,
    window_cursor, window_cycle_tabstop, window_defbutton, window_destroy, window_focus,
    window_focus_info, window_get_client_size, window_get_focus, window_get_maximize,
    window_get_minimize, window_get_origin, window_get_size, window_get_visible, window_hide,
    window_hotkey, window_maximize, window_minimize, window_modal, window_next_tabstop,
    window_origin, window_overlay, window_panel, window_previous_tabstop, window_show,
    window_stop_modal, window_title, window_update, S2Df, V2Df,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::rc::Rc;

use crate::draw_2d::{Color, Image, Point2D, Rect2D, Size2D};
use crate::gui::event::{PositionEvent, SizeEvent, WindowCloseEvent};
use crate::gui::{
    define_object, listener, AsObject, Button, Callback, Control, FocusInfo, Menu, Panel,
};
use crate::types::{Align, GuiCursor, GuiFocus, GuiTab, KeyCode, ModifierKey, WindowFlags};

struct HotkeyContext {
    key: i32,
    modifiers: u32,
    window: Window,
}

#[derive(Default)]
pub(crate) struct WindowProps {
    menu_bar: RefCell<Option<Menu>>,
    default_button: RefCell<Option<Button>>,
    panel: RefCell<Option<Panel>>,
    on_close: Callback<WindowCloseEvent, bool>,
    on_moved: Callback<PositionEvent>,
    on_resize: Callback<SizeEvent>,
    on_color_change: Callback<Color>,
    on_hotkey: RefCell<HashMap<(i32, u32), Rc<dyn Fn() + 'static>>>,
    on_hotkey_context: RefCell<HashMap<(i32, u32), *mut HotkeyContext>>,
}

define_object!(Window, WindowInner, Window, WindowProps);

impl Drop for WindowProps {
    fn drop(&mut self) {
        for (_, context) in self.on_hotkey_context.borrow_mut().drain() {
            unsafe {
                let _ = Box::from_raw(context);
            };
        }
    }
}

impl Window {
    pub(crate) fn destroy(&self) {
        self.inner(|inner| {
            let mut window = inner.ptr.get();
            unsafe { window_destroy(&mut window) };
            inner.ptr.set(window);
        });
    }
}

impl Window {
    /// Creates a window with default flags (`WindowFlags::Title | WindowFlags::Close`).
    pub fn new() -> Self {
        Self::new_with_flags(WindowFlags::Title | WindowFlags::Close)
    }

    /// Creates a window with the specified [`WindowFlags`] (`window_create`).
    pub fn new_with_flags(flags: WindowFlags) -> Self {
        unsafe { Self::from_raw(window_create(flags.bits() as u32)) }
    }

    /// Sets the close event handler (`window_OnClose`).
    ///
    /// Return `true` to allow the window to close, or `false` to cancel closing.
    pub fn set_on_close_handler<F>(&self, handler: F)
    where
        F: Fn(&WindowCloseEvent) -> bool + 'static,
    {
        self.inner(|inner| *inner.props.on_close.borrow_mut() = Some(Rc::new(handler)));
        let listener = listener!(self.as_ptr(), WindowInner, on_close(WindowCloseEvent) -> bool);
        unsafe { window_OnClose(self.as_ptr(), listener) }
    }

    /// Sets the window moved event handler (`window_OnMoved`).
    pub fn set_on_moved_handler<F>(&self, handler: F)
    where
        F: Fn(&PositionEvent) + 'static,
    {
        self.inner(|inner| *inner.props.on_moved.borrow_mut() = Some(Rc::new(handler)));
        let listener = listener!(self.as_ptr(), WindowInner, on_moved(PositionEvent));
        unsafe { window_OnMoved(self.as_ptr(), listener) }
    }

    /// Sets the window resized event handler (`window_OnResize`).
    pub fn set_on_resize_handler<F>(&self, handler: F)
    where
        F: Fn(&SizeEvent) + 'static,
    {
        self.inner(|inner| *inner.props.on_resize.borrow_mut() = Some(Rc::new(handler)));
        let listener = listener!(self.as_ptr(), WindowInner, on_resize(SizeEvent));
        unsafe { window_OnResize(self.as_ptr(), listener) }
    }

    /// Attaches the main [`Panel`] to the window (`window_panel`).
    ///
    /// The window size is computed from the panel's natural layout size. To avoid leaks,
    /// a different panel must not be attached after one has already been set.
    ///
    /// # Panics
    /// Panics if `panel` has no layout at index `0`, or (in debug builds) if a different
    /// panel has already been attached.
    pub fn set_panel<T>(&self, panel: T)
    where
        T: AsObject<Panel>,
    {
        let panel = panel.as_object();
        assert!(panel.layout(0).is_some(), "Panel has no layout in it.");

        // Check if the same panel has already been set.
        if Some(Some(panel.as_ptr()))
            == self.inner(|x| x.props.panel.borrow().as_ref().map(|x| x.as_ptr()))
        {
            return;
        }

        debug_assert_eq!(
            self.inner(|x| x.props.panel.borrow().is_none()),
            Some(true),
            "Panel has already been set."
        );

        unsafe { window_panel(self.as_ptr(), panel.as_ptr()) };
        self.inner(|inner| *inner.props.panel.borrow_mut() = Some(panel.clone()));
    }

    /// Sets the text shown in the window title bar (`window_title`).
    pub fn set_title(&self, text: &str) {
        let text = CString::new(text).unwrap();
        unsafe { window_title(self.as_ptr(), text.as_ptr()) }
    }

    /// Shows the window (`window_show`). Windows are created hidden by default.
    pub fn show(&self) {
        unsafe { window_show(self.as_ptr()) }
    }

    /// Hides the window (`window_hide`).
    pub fn hide(&self) {
        unsafe { window_hide(self.as_ptr()) }
    }

    /// Displays the window as an overlay anchored at `parent`'s origin (`window_overlay`).
    pub fn overlay(&self, parent: Self) {
        unsafe {
            window_overlay(
                self.as_ptr(),
                parent.as_ptr(),
                nappgui_sys::window_get_origin(parent.as_ptr()),
                Align::Left as _,
                Align::Left as _,
            );
        }
    }

    /// Displays the window modally over `parent` and returns the code passed to [`Window::stop_modal`] (`window_modal`).
    pub fn modal(&self, parent: Self) -> u32 {
        unsafe { window_modal(self.as_ptr(), parent.as_ptr()) }
    }

    /// Ends the modal loop of this window with `return_value` (`window_stop_modal`).
    pub fn stop_modal<T>(&self, return_value: T)
    where
        T: Into<u32>,
    {
        unsafe {
            window_stop_modal(self.as_ptr(), return_value.into());
        }
    }

    /// Registers a keyboard shortcut handler on this window (`window_hotkey`).
    pub fn set_on_hotkey_handler<F>(&self, key: KeyCode, modifiers: ModifierKey, handler: F)
    where
        F: Fn() + 'static,
    {
        let key = key.into();
        let modifiers = modifiers.bits();
        let id = (key, modifiers);
        self.inner(|inner| {
            inner
                .props
                .on_hotkey
                .borrow_mut()
                .insert(id, Rc::new(handler))
        });

        extern "C" fn shim(obj: *mut std::ffi::c_void, _event: *mut nappgui_sys::Event) {
            let f = {
                let context = unsafe { &*(obj as *mut HotkeyContext) };
                let id = (context.key, context.modifiers);
                context
                    .window
                    .inner(|obj| obj.props.on_hotkey.borrow().get(&id).cloned())
                    .flatten()
            };
            if let Some(f) = f {
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f()));
            }
        }

        let context = Box::into_raw(Box::new(HotkeyContext {
            key,
            modifiers,
            window: self.clone(),
        }));

        self.inner(|inner| {
            if let Some(old) = inner.props.on_hotkey_context.borrow_mut().insert(id, context) {
                unsafe {
                    let _ = Box::from_raw(old);
                }
            }
        });

        let listener = unsafe { listener_imp(context as _, Some(shim)) };
        unsafe {
            window_hotkey(self.as_ptr(), key as _, modifiers as _, listener);
        }
    }

    /// Returns `true` if the window is currently visible (`window_get_visible`).
    pub fn is_visible(&self) -> bool {
        unsafe { window_get_visible(self.as_ptr()) != 0 }
    }

    /// Removes all keyboard shortcuts registered on this window (`window_clear_hotkeys`).
    pub fn clear_hotkeys(&self) {
        unsafe { window_clear_hotkeys(self.as_ptr()) }
        self.inner(|inner| {
            inner.props.on_hotkey.borrow_mut().clear();
            for (_, context) in inner.props.on_hotkey_context.borrow_mut().drain() {
                unsafe {
                    let _ = Box::from_raw(context);
                }
            }
        });
    }

    /// Enables or disables cyclic tabstop navigation (`window_cycle_tabstop`).
    pub fn cycle_tabstop(&self, cycle: bool) {
        let cycle = cycle as _;
        unsafe { window_cycle_tabstop(self.as_ptr(), cycle) }
    }

    /// Moves keyboard focus to the next control in the tab order (`window_next_tabstop`).
    pub fn next_tabstop(&self) -> GuiFocus {
        let focus = unsafe { window_next_tabstop(self.as_ptr()) };
        GuiFocus::try_from(focus).unwrap()
    }

    /// Moves keyboard focus to the previous control in the tab order (`window_previous_tabstop`).
    pub fn previous_tabstop(&self) -> GuiFocus {
        let focus = unsafe { window_previous_tabstop(self.as_ptr()) };
        GuiFocus::try_from(focus).unwrap()
    }

    /// Moves keyboard focus to `control` (`window_focus`).
    pub fn set_focus<T>(&self, control: T) -> GuiFocus
    where
        T: AsObject<Control>,
    {
        let focus = unsafe { window_focus(self.as_ptr(), control.as_object().as_ptr()) };
        GuiFocus::try_from(focus).unwrap()
    }

    /// Returns the control currently holding keyboard focus, if any (`window_get_focus`).
    pub fn focus(&self) -> Option<Control> {
        let control = unsafe { window_get_focus(self.as_ptr()) };
        if control.is_null() {
            None
        } else {
            Some(Control::from_raw(control))
        }
    }

    /// Returns context information about the current focus transition (`window_focus_info`).
    pub fn focus_info(&self) -> FocusInfo {
        let mut raw_info = nappgui_sys::FocusInfo {
            action: nappgui_sys::_gui_tab_t_ekGUI_TAB_KEY,
            next: std::ptr::null_mut() as _,
        };

        unsafe { window_focus_info(self.as_ptr(), &mut raw_info) };

        FocusInfo {
            action: GuiTab::try_from(raw_info.action).unwrap(),
            next: raw_info.next,
        }
    }

    /// Recalculates control positions and sizes after modifying any layout (`window_update`).
    pub fn update(&self) {
        unsafe { window_update(self.as_ptr()) }
    }

    /// Returns `true` if the window is maximized (`window_get_maximize`).
    pub fn is_maximized(&self) -> bool {
        unsafe { window_get_maximize(self.as_ptr()) != 0 }
    }

    /// Maximizes the window (`window_maximize`).
    ///
    /// Has no effect if the window was created without [`WindowFlags::Resizable`].
    pub fn maximize(&self) {
        unsafe { window_maximize(self.as_ptr()) }
    }

    /// Returns `true` if the window is minimized (`window_get_minimize`).
    pub fn is_minimized(&self) -> bool {
        unsafe { window_get_minimize(self.as_ptr()) != 0 }
    }

    /// Minimizes the window (`window_minimize`).
    ///
    /// Has no effect if the window was created without [`WindowFlags::Resizable`].
    pub fn minimize(&self) {
        unsafe { window_minimize(self.as_ptr()) }
    }

    /// Moves the window origin to desktop coordinates `(x, y)` (`window_origin`).
    pub fn set_origin(&self, x: f32, y: f32) {
        unsafe {
            window_origin(self.as_ptr(), V2Df { x, y });
        }
    }

    /// Returns the window origin in desktop coordinates (`window_get_origin`).
    pub fn origin(&self) -> Point2D {
        unsafe {
            let origin = window_get_origin(self.as_ptr());
            std::mem::transmute(origin)
        }
    }

    /// Returns the outer window dimensions including decorations (`window_get_size`).
    pub fn size(&self) -> Size2D {
        unsafe {
            let size = window_get_size(self.as_ptr());
            std::mem::transmute(size)
        }
    }

    /// Sets the interior client area size of the window (`window_client_size`).
    pub fn set_client_size(&self, width: f32, height: f32) {
        unsafe { window_client_size(self.as_ptr(), S2Df { width, height }) }
    }

    /// Returns the interior client area size of the window (`window_get_client_size`).
    pub fn client_size(&self) -> Size2D {
        unsafe {
            let size = window_get_client_size(self.as_ptr());
            std::mem::transmute(size)
        }
    }

    /// Returns the bounding rectangle of `control` in window client coordinates (`window_control_frame`).
    ///
    /// `control` must belong to this window, be enabled, and be visible.
    pub fn control_frame<T>(&self, control: T) -> Rect2D
    where
        T: AsObject<Control>,
    {
        unsafe {
            let rect = window_control_frame(self.as_ptr(), control.as_object().as_ptr());
            std::mem::transmute(rect)
        }
    }

    /// Converts a point from window client coordinates to screen coordinates (`window_client_to_screen`).
    pub fn client_to_screen(&self, x: f32, y: f32) -> Point2D {
        unsafe {
            let pos = window_client_to_screen(self.as_ptr(), V2Df { x, y });
            std::mem::transmute(pos)
        }
    }

    /// Sets the default button triggered when pressing `Enter` (`window_defbutton`).
    ///
    /// Replaces any previous default button. `button` must belong to the active layout.
    pub fn set_default_button<T>(&self, button: T)
    where
        T: AsObject<Button>,
    {
        let button = button.as_object();
        self.inner(|inner| *inner.props.default_button.borrow_mut() = Some(button));
        unsafe { window_defbutton(self.as_ptr(), button.as_ptr()) }
    }

    /// Changes the mouse cursor for this window (`window_cursor`).
    ///
    /// `(hot_x, hot_y)` specifies the cursor hotspot within `image`.
    pub fn set_cursor(&self, cursor: GuiCursor, image: &Image, hot_x: f32, hot_y: f32) {
        unsafe { window_cursor(self.as_ptr(), cursor as i32, image.as_ptr(), hot_x, hot_y) }
    }

    /// Installs the application menu bar associated with this window (`osapp_menubar`).
    pub fn set_menubar(&self, menu: Menu) {
        self.inner(|inner| *inner.props.menu_bar.borrow_mut() = Some(menu.clone()));
        unsafe { osapp_menubar(menu.as_ptr(), self.as_ptr()) }
    }

    /// Launches the directory selection dialog.
    ///
    /// # Remarks
    /// It will be launched in modal. parent will remain locked until the dialog is accepted.
    pub fn launch_select_dir_dialog(&self, caption: &str, start_dir: &str) -> Option<String> {
        let caption = CString::new(caption).unwrap();
        let start_dir = CString::new(start_dir).unwrap();
        let dir = unsafe { comwin_select_dir(self.as_ptr(), caption.as_ptr(), start_dir.as_ptr()) };
        if dir.is_null() {
            return None;
        }
        let dir = unsafe { CStr::from_ptr(dir) };
        Some(dir.to_string_lossy().into_owned())
    }

    /// Launch the open file dialog.
    pub fn launch_open_file_dialog(
        &self,
        caption: &str,
        file_types: &[&str],
        start_dir: &str,
        filename: &str,
    ) -> Option<String> {
        let types: Box<[CString]> = file_types
            .iter()
            .map(|x| CString::new(*x).unwrap())
            .collect();
        let mut types: Box<[*const std::ffi::c_char]> = types.iter().map(|x| x.as_ptr()).collect();
        let caption = CString::new(caption).unwrap();
        let start_dir = CString::new(start_dir).unwrap();
        let filename = CString::new(filename).unwrap();
        let file = unsafe {
            comwin_open_file(
                self.as_ptr(),
                caption.as_ptr(),
                types.as_mut_ptr(),
                types.len() as _,
                start_dir.as_ptr(),
                filename.as_ptr(),
            )
        };
        if file.is_null() {
            return None;
        }
        let file = unsafe { std::ffi::CStr::from_ptr(file) };
        Some(file.to_string_lossy().into_owned())
    }

    /// Launch the save file dialog.
    pub fn launch_save_file_dialog(
        &self,
        caption: &str,
        file_types: &[&str],
        start_dir: &str,
        filename: &str,
    ) -> Option<String> {
        let types: Box<[CString]> = file_types
            .iter()
            .map(|x| CString::new(*x).unwrap())
            .collect();
        let mut types: Box<[*const std::ffi::c_char]> = types.iter().map(|x| x.as_ptr()).collect();
        let caption = CString::new(caption).unwrap();
        let start_dir = CString::new(start_dir).unwrap();
        let filename = CString::new(filename).unwrap();

        let file = unsafe {
            comwin_save_file(
                self.as_ptr(),
                caption.as_ptr(),
                types.as_mut_ptr(),
                types.len() as _,
                start_dir.as_ptr(),
                filename.as_ptr(),
            )
        };
        if file.is_null() {
            return None;
        }
        let file = unsafe { std::ffi::CStr::from_ptr(file) };
        Some(file.to_string_lossy().into_owned())
    }

    /// Launch the color selection dialog.
    pub fn launch_color_dialog<F>(
        &self,
        title: &str,
        x: f32,
        y: f32,
        halign: Align,
        valign: Align,
        current: Color,
        colors: &[Color],
        on_change: F,
    ) where
        F: Fn(&Color) + 'static,
    {
        self.inner(|inner| *inner.props.on_color_change.borrow_mut() = Some(Rc::new(on_change)));

        extern "C" fn shim(obj: *mut std::ffi::c_void, event: *mut nappgui_sys::Event) {
            let Some(Some(on_change)) = crate::gui::global_object(obj as _, |x: &WindowInner| {
                x.props.on_color_change.borrow().clone()
            }) else {
                return;
            };
            let color_ptr = unsafe {
                nappgui_sys::event_params_imp(event, c"color_t".as_ptr())
                    as *const nappgui_sys::color_t
            };
            if color_ptr.is_null() {
                return;
            }
            let color = Color::new(unsafe { *color_ptr });
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| on_change(&color)));
        }

        let listener = unsafe { nappgui_sys::listener_imp(self.as_ptr() as _, Some(shim)) };
        let title = CString::new(title).unwrap();
        let mut colors: Vec<u32> = colors.iter().map(|color| color.inner).collect();

        unsafe {
            comwin_color(
                self.as_ptr(),
                title.as_ptr(),
                x,
                y,
                halign as _,
                valign as _,
                current.inner,
                colors.as_mut_ptr(),
                colors.len() as _,
                listener,
            );
        }
    }
}

impl Window {
    /// Open an overlay at an explicit screen position and anchor (NAppGUI 1.7).
    pub fn overlay_at(&self, parent: Self, origin: Point2D, horizontal: Align, vertical: Align) {
        unsafe {
            window_overlay(
                self.as_ptr(),
                parent.as_ptr(),
                V2Df {
                    x: origin.x,
                    y: origin.y,
                },
                horizontal as _,
                vertical as _,
            )
        }
    }
}
