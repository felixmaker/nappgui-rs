use nappgui_sys::{
    splitview_get_pos, splitview_horizontal, splitview_minsize0, splitview_minsize1, splitview_panel, splitview_pos,
    splitview_splitview, splitview_tableview, splitview_textview, splitview_vertical, splitview_view,
    splitview_visible0, splitview_visible1, splitview_webview,
};

use crate::{
    gui::{define_object, Panel, TableView, TextView, View, WebView},
    types::SplitMode,
};

#[derive(Default)]
pub(crate) struct SplitViewProps {}

define_object!(SplitView, SplitViewInner, SplitView, SplitViewProps);

impl SplitView {
    /// Creates a split view divided horizontally (`splitview_horizontal`).
    pub fn new() -> Self {
        unsafe { SplitView::from_raw(splitview_horizontal()) }
    }

    /// Creates a split view divided vertically (`splitview_vertical`).
    pub fn new_vertical() -> Self {
        unsafe { SplitView::from_raw(splitview_vertical()) }
    }

    /// Adds a supported child control (view, text view, web view, table view, panel, or nested split view).
    ///
    /// For nested [`SplitView`] and [`Panel`] children, `tabstop` is ignored by NAppGUI.
    pub fn add_control<T>(&self, control: &T, tabstop: bool)
    where
        T: SplitViewInsertChildTrait,
    {
        control.insert_into_splitview(self, tabstop);
    }

    /// Sets the divider position according to `mode` (`splitview_pos`).
    pub fn set_position(&self, mode: SplitMode, pos: f32) {
        unsafe { splitview_pos(self.as_ptr(), mode as _, pos) }
    }

    /// Returns the divider position according to `mode` (`splitview_get_pos`).
    pub fn position(&self, mode: SplitMode) -> f32 {
        unsafe { splitview_get_pos(self.as_ptr(), mode as _) }
    }

    /// Shows or hides the first (left/top) child (`splitview_visible0`).
    pub fn set_first_visible(&self, visible: bool) {
        unsafe { splitview_visible0(self.as_ptr(), visible as _) }
    }

    /// Shows or hides the second (right/bottom) child (`splitview_visible1`).
    pub fn set_last_visible(&self, visible: bool) {
        unsafe { splitview_visible1(self.as_ptr(), visible as _) }
    }

    /// Sets the minimum size of the first (left/top) child (`splitview_minsize0`).
    pub fn set_first_min_size(&self, size: f32) {
        unsafe { splitview_minsize0(self.as_ptr(), size) }
    }

    /// Sets the minimum size of the second (right/bottom) child (`splitview_minsize1`).
    pub fn set_last_min_size(&self, size: f32) {
        unsafe { splitview_minsize1(self.as_ptr(), size) }
    }
}

/// Trait implemented by controls that can be added as children of a [`SplitView`].
pub trait SplitViewInsertChildTrait {
    /// Inserts this control as a child of `split_view`.
    fn insert_into_splitview(&self, split_view: &SplitView, tabstop: bool);
}

impl SplitViewInsertChildTrait for View {
    fn insert_into_splitview(&self, split_view: &SplitView, tabstop: bool) {
        unsafe { splitview_view(split_view.as_ptr(), self.as_ptr(), tabstop as _) }
    }
}

impl SplitViewInsertChildTrait for TextView {
    fn insert_into_splitview(&self, split_view: &SplitView, tabstop: bool) {
        unsafe { splitview_textview(split_view.as_ptr(), self.as_ptr(), tabstop as _) }
    }
}

impl SplitViewInsertChildTrait for WebView {
    fn insert_into_splitview(&self, split_view: &SplitView, tabstop: bool) {
        unsafe { splitview_webview(split_view.as_ptr(), self.as_ptr(), tabstop as _) }
    }
}

impl SplitViewInsertChildTrait for SplitView {
    fn insert_into_splitview(&self, split_view: &SplitView, _tabstop: bool) {
        unsafe { splitview_splitview(split_view.as_ptr(), self.as_ptr()) }
    }
}

impl SplitViewInsertChildTrait for Panel {
    fn insert_into_splitview(&self, split_view: &SplitView, _tabstop: bool) {
        unsafe { splitview_panel(split_view.as_ptr(), self.as_ptr()) }
    }
}

impl SplitViewInsertChildTrait for TableView {
    fn insert_into_splitview(&self, split_view: &SplitView, tabstop: bool) {
        unsafe { splitview_tableview(split_view.as_ptr(), self.as_ptr(), tabstop as _) }
    }
}
