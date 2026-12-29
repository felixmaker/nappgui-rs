use std::cell::{Cell, RefCell};

use nappgui_sys::{
    panel_create, panel_custom, panel_layout, panel_scroll, panel_size, panel_update,
    panel_viewport, panel_visible_layout,
};

use crate::gui::{define_object, Layout};

#[derive(Default)]
pub(crate) struct PanelProps {
    scroll: Cell<bool>,
    layouts: RefCell<Vec<Layout>>,
}

define_object!(Panel, PanelInner, Panel, PanelProps);

impl Panel {
    /// Creates an empty panel without scrollbars or border (`panel_create`).
    pub fn new() -> Self {
        unsafe { Self::from_raw(panel_create()) }
    }

    /// Creates a panel with optional horizontal and vertical scrollbars (`panel_scroll`).
    pub fn new_scroll(hscroll: bool, vscroll: bool) -> Self {
        let panel = unsafe { Self::from_raw(panel_scroll(hscroll as _, vscroll as _)) };
        panel.inner(|inner| inner.props.scroll.set(hscroll || vscroll));
        panel
    }

    /// Creates a panel with configurable scrollbars and border (`panel_custom`).
    pub fn new_custom(hscroll: bool, vscroll: bool, border: bool) -> Self {
        let panel =
            unsafe { Self::from_raw(panel_custom(hscroll as _, vscroll as _, border as _)) };
        panel.inner(|inner| inner.props.scroll.set(hscroll || vscroll));
        panel
    }

    /// Sets the default visible area size of the panel (`panel_size`).
    pub fn set_size(&self, width: f32, height: f32) {
        let size = nappgui_sys::S2Df { width, height };
        unsafe { panel_size(self.as_ptr(), size) }
    }

    /// Adds a [`Layout`] to the panel and returns its zero-based index (`panel_layout`).
    ///
    /// A panel may hold multiple layouts; the first added layout is initially active.
    /// Switch active layouts with [`Panel::set_visible_layout`].
    pub fn add_layout(&self, layout: Layout) -> u32 {
        let result = unsafe { panel_layout(self.as_ptr(), layout.as_ptr()) };
        self.inner(|inner| inner.props.layouts.borrow_mut().push(layout));
        result
    }

    /// Returns a previously added layout at `index`, if present in this wrapper's cache.
    ///
    /// Note: layouts added solely from C are not tracked here.
    pub fn layout(&self, index: u32) -> Option<Layout> {
        self.inner(|inner| inner.props.layouts.borrow().get(index as usize).cloned())?
    }

    /// Selects the active layout inside the panel (`panel_visible_layout`).
    ///
    /// Call [`Panel::update`] to apply the change to the parent window.
    pub fn set_visible_layout(&self, index: u32) {
        unsafe { panel_visible_layout(self.as_ptr(), index as _) }
    }

    /// Recalculates and updates the window containing this panel (`panel_update`).
    ///
    /// Equivalent to calling `window.update()`.
    pub fn update(&self) {
        unsafe { panel_update(self.as_ptr()) }
    }

    /// Returns the visible viewport rectangle as `((x, y), (width, height))` (`panel_viewport`).
    ///
    /// For panels without scrollbars, returns `((0.0, 0.0), (0.0, 0.0))`.
    pub fn viewport(&self) -> ((f32, f32), (f32, f32)) {
        let mut position = nappgui_sys::V2Df { x: 0.0, y: 0.0 };
        let mut size = nappgui_sys::S2Df {
            width: 0.0,
            height: 0.0,
        };
        unsafe { panel_viewport(self.as_ptr(), &mut position, &mut size) };
        ((position.x, position.y), (size.width, size.height))
    }
}

impl Panel {
    /// Configures whether each scrollable axis may shrink below its natural size (`panel_scroll_mode`).
    pub fn set_scroll_mode(&self, horizontal: bool, vertical: bool) {
        unsafe { nappgui_sys::panel_scroll_mode(self.as_ptr(), horizontal as _, vertical as _) }
    }
    /// Transfers native user data ownership to this panel (`panel_data_imp`).
    ///
    /// # Safety
    /// Call at most once with a valid allocation and matching `destroy` callback.
    /// NAppGUI takes ownership afterwards, and `destroy` must not unwind across C.
    pub unsafe fn set_data_raw(
        &self,
        data: *mut std::ffi::c_void,
        destroy: nappgui_sys::FPtr_destroy,
    ) {
        let mut data = data;
        unsafe { nappgui_sys::panel_data_imp(self.as_ptr(), &mut data, destroy) }
    }
    /// Borrows the native user-data pointer owned by this panel (`panel_get_data_imp`).
    pub fn data_raw(&self) -> *mut std::ffi::c_void {
        unsafe { nappgui_sys::panel_get_data_imp(self.as_ptr()) }
    }
}
