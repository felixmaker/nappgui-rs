use std::{cell::RefCell, ffi::CString};

use nappgui_sys::{
    cell_dbind_imp, cell_empty, cell_enabled, cell_padding4, cell_visible, dbind_create_imp,
    dbind_destroy_imp, layout_bgcolor, layout_cell, layout_control, layout_create,
    layout_dbind_imp, layout_dbind_obj_imp, layout_group, layout_halign, layout_hexpandn,
    layout_hmargin, layout_hsize, layout_insert_col, layout_insert_row, layout_margin4,
    layout_ncols, layout_nrows, layout_panel_replace, layout_remove_col, layout_remove_row,
    layout_show_col, layout_show_row, layout_skcolor, layout_taborder, layout_tabstop,
    layout_update, layout_valign, layout_vexpandn, layout_vmargin, layout_vsize,
};

use crate::{
    core::dbind::dbind_struct,
    draw_2d::Color,
    types::{Align, GuiOrient},
};

use super::*;

#[derive(Default)]
pub(crate) struct LayoutProps {
    on_binding_change: Callback<crate::core::Event, bool>,
    object_type: RefCell<Option<CString>>,
    object: RefCell<Option<*mut ()>>,
}

define_object!(Layout, LayoutInner, Layout, LayoutProps);

impl Drop for LayoutProps {
    fn drop(&mut self) {
        if let Some(obj) = self.object.borrow_mut().as_mut() {
            if let Some(ty) = self.object_type.borrow().as_ref() {
                unsafe { dbind_destroy_imp(obj as *mut *mut () as _, ty.as_ptr()) };
            }
        }
    }
}

impl Layout {
    /// Creates a new grid layout with `ncols` columns and `nrows` rows (`layout_create`).
    pub fn new(ncols: u32, nrows: u32) -> Self {
        let layout = unsafe { layout_create(ncols, nrows) };
        Self::from_raw(layout)
    }

    /// Returns the number of columns in the layout (`layout_ncols`).
    pub fn ncols(&self) -> u32 {
        unsafe { layout_ncols(self.as_ptr()) }
    }

    /// Returns the number of rows in the layout (`layout_nrows`).
    pub fn nrows(&self) -> u32 {
        unsafe { layout_nrows(self.as_ptr()) }
    }

    /// Returns the [`Control`] placed in cell `(col, row)`, or `None` if empty (`layout_control`).
    pub fn control(&self, col: u32, row: u32) -> Option<Control> {
        let control = unsafe { layout_control(self.as_ptr(), col, row) };
        if control.is_null() {
            None
        } else {
            Some(Control::from_raw(control))
        }
    }

    /// Places a control or nested layout into cell `(col, row)`.
    ///
    /// # Panics
    /// Panics if `col >= self.ncols()` or `row >= self.nrows()`.
    pub fn set_control<T>(&self, col: u32, row: u32, control: T)
    where
        T: LayoutControl,
    {
        assert!(col < self.ncols());
        assert!(row < self.nrows());

        control.insert_in_layout(*self, col, row);
    }

    /// Replaces the existing [`Panel`] in cell `(col, row)` with `panel` (`layout_panel_replace`).
    ///
    /// # Safety
    /// Cell `(col, row)` must currently contain a [`Panel`]. The previous panel is
    /// irreversibly destroyed by NAppGUI, so existing handles to it become invalid.
    ///
    /// # Panics
    /// Panics if `col >= self.ncols()` or `row >= self.nrows()`.
    pub unsafe fn panel_replace(&self, panel: Panel, col: u32, row: u32) {
        assert!(col < self.ncols());
        assert!(row < self.nrows());

        unsafe { layout_panel_replace(self.as_ptr(), panel.as_ptr(), col, row) }
    }

    /// Insert a new column into the layout.
    ///
    /// # Remarks
    ///
    /// Empty cells are inserted that will not affect the layout of the window.
    ///
    /// # Panics
    ///
    /// Panics if col is out of bounds (`col > ncols()`).
    pub fn insert_column(&self, col: u32) {
        assert!(col <= self.ncols());

        unsafe { layout_insert_col(self.as_ptr(), col) };
    }

    /// Insert a new row into the layout.
    ///
    /// # Remarks
    ///
    /// Empty cells are inserted that will not affect the layout of the window.
    ///
    /// # Panics
    ///
    /// Panics if row is out of bounds (`row > nrows()`).
    pub fn insert_row(&self, row: u32) {
        assert!(row <= self.nrows());

        unsafe { layout_insert_row(self.as_ptr(), row) };
    }

    /// Deletes an existing column in the layout.
    ///
    /// # Remarks
    ///
    /// All cell content (controls/sub-layouts) is irreversibly deleted.
    ///
    /// # Panics
    ///
    /// Panics if col is out of bounds.
    pub fn remove_column(&self, col: u32) {
        assert!(col < self.ncols());

        unsafe { layout_remove_col(self.as_ptr(), col) };
    }

    /// Deletes an existing row in the layout.
    ///
    /// # Remarks
    /// All cell content (controls/sub-layouts) is irreversibly deleted.
    ///
    /// # Panics
    ///
    /// Panics if row is out of bounds.
    pub fn remove_row(&self, row: u32) {
        assert!(row < self.nrows());

        unsafe { layout_remove_row(self.as_ptr(), row) };
    }

    /// Set how the keyboard focus will move when you press \[TAB\].
    pub fn set_taborder(&self, taborder: GuiOrient) {
        unsafe { layout_taborder(self.as_ptr(), taborder as _) };
    }

    /// Sets whether or not a cell in the layout will receive keyboard focus when navigating
    /// with \[TAB\]-\[SHIFT\]\[TAB\].
    ///
    /// # Panics
    ///
    /// Panics if col or row is out of bounds.
    pub fn set_tabstop(&self, col: u32, row: u32, tabstop: bool) {
        assert!(col < self.ncols());
        assert!(row < self.nrows());

        unsafe { layout_tabstop(self.as_ptr(), col, row, tabstop as _) };
    }

    /// Set a fixed width for a layout column.
    ///
    /// # Panics
    ///
    /// Panics if col is out of bounds.
    pub fn set_horizontal_size(&self, col: u32, width: f32) {
        assert!(col < self.ncols());

        unsafe { layout_hsize(self.as_ptr(), col, width) };
    }

    /// Set a fixed height for a layout row.
    ///
    /// # Panics
    ///
    /// Panics if row is out of bounds.
    pub fn set_vertical_size(&self, row: u32, height: f32) {
        assert!(row < self.nrows());

        unsafe { layout_vsize(self.as_ptr(), row, height) };
    }

    /// Establish an inter-column margin within the layout. It is the separation between two
    /// consecutive columns.
    ///
    /// # Panics
    ///
    /// Panics if col is out of bounds.
    pub fn set_horizontal_margin(&self, col: u32, margin: f32) {
        assert!(col + 1 < self.ncols());

        unsafe { layout_hmargin(self.as_ptr(), col, margin) };
    }

    /// Set an inter-row margin within the layout. It is the separation between two consecutive rows.
    ///
    /// # Panics
    ///
    /// Panics if row is out of bounds.
    pub fn set_vertical_margin(&self, row: u32, margin: f32) {
        assert!(row + 1 < self.nrows());

        unsafe { layout_vmargin(self.as_ptr(), row, margin) };
    }

    /// Set the columns to expand horizontally.
    ///
    /// # Remarks
    ///
    /// `cols`: The columns to expand horizontally.
    /// `weights`: The weights of the columns. `weights.len() == cols.len()`, non-negative, summing to `1.0`.
    pub fn set_horizontal_expand(&self, cols: &[u32], weights: &[f32]) {
        assert!(!cols.is_empty());
        assert_eq!(cols.len(), weights.len());

        for col in cols {
            assert!(*col < self.ncols());
        }
        assert!(weights.iter().all(|w| *w >= 0.0));
        let sum: f32 = weights.iter().sum();
        assert!((sum - 1.0).abs() < 1e-3, "expand weights must sum to 1.0 (got {})", sum);

        unsafe {
            layout_hexpandn(
                self.as_ptr(),
                cols.len() as _,
                cols.as_ptr(),
                weights.as_ptr(),
            )
        };
    }

    /// Set the rows that will expand vertically.
    ///
    /// # Remarks
    ///
    /// `rows`: The rows to expand vertically.
    /// `weights`: The weights of the rows. `weights.len() == rows.len()`, non-negative, summing to `1.0`.
    pub fn set_vertical_expand(&self, rows: &[u32], weights: &[f32]) {
        assert!(!rows.is_empty());
        assert_eq!(rows.len(), weights.len());

        for row in rows {
            assert!(*row < self.nrows());
        }
        assert!(weights.iter().all(|w| *w >= 0.0));
        let sum: f32 = weights.iter().sum();
        assert!((sum - 1.0).abs() < 1e-3, "expand weights must sum to 1.0 (got {})", sum);

        unsafe {
            layout_vexpandn(
                self.as_ptr(),
                rows.len() as _,
                rows.as_ptr(),
                weights.as_ptr(),
            )
        };
    }

    /// Sets the horizontal alignment of a cell. It will take effect when the column is
    /// wider than the cell.
    ///
    /// # Panics
    ///
    /// Panics if col or row is out of bounds.
    pub fn set_horizontal_align(&self, col: u32, row: u32, align: Align) {
        assert!(col < self.ncols());
        assert!(row < self.nrows());

        unsafe { layout_halign(self.as_ptr(), col, row, align as _) };
    }

    /// Sets the vertical alignment of a cell. It will take effect when the row is
    /// taller than the cell.
    ///
    /// # Panics
    ///
    /// Panics if col or row is out of bounds.
    pub fn set_vertical_align(&self, col: u32, row: u32, align: Align) {
        assert!(col < self.ncols());
        assert!(row < self.nrows());

        unsafe { layout_valign(self.as_ptr(), col, row, align as _) };
    }

    /// Show or hide a layout column.
    ///
    /// # Panics
    ///
    /// Panics if col is out of bounds.
    pub fn set_column_visible(&self, col: u32, visible: bool) {
        assert!(col < self.ncols());

        unsafe { layout_show_col(self.as_ptr(), col, visible as _) };
    }

    /// Show or hide a layout row.
    ///
    /// # Panics
    ///
    /// Panics if row is out of bounds.
    pub fn set_row_visible(&self, row: u32, visible: bool) {
        assert!(row < self.nrows());

        unsafe { layout_show_row(self.as_ptr(), row, visible as _) };
    }

    /// Set margins for the layout border.
    pub fn set_margin(&self, top: f32, right: f32, button: f32, left: f32) {
        unsafe { layout_margin4(self.as_ptr(), top, right, button, left) };
    }

    /// Assign a background color to the layout.
    pub fn set_background_color(&self, color: Color) {
        unsafe { layout_bgcolor(self.as_ptr(), color.inner) };
    }

    /// Assign a color to the edge of the layout.
    pub fn set_border_color(&self, color: Color) {
        unsafe { layout_skcolor(self.as_ptr(), color.inner) };
    }

    /// Sets a GroupBox type decoration around the layout.
    pub fn set_group(&self, group: bool, text: &str) {
        let text = CString::new(text).unwrap();
        unsafe { layout_group(self.as_ptr(), group as _, text.as_ptr()) };
    }

    /// Update the window associated with the layout.
    pub fn update(&self) {
        unsafe { layout_update(self.as_ptr()) };
    }

    /// Bind a struct within a layout.
    pub fn dbind(&self, ty: &str) {
        let ty = CString::new(ty).unwrap();
        self.inner(|inner| {
            assert!(
                inner.props.object_type.borrow().is_none(),
                "Layout::dbind called on an already data-bound layout"
            );
            dbind_struct(&ty, |obj| unsafe {
                layout_dbind_imp(
                    inner.ptr.get(),
                    binding_listener(self.0),
                    obj.ty.as_ptr(),
                    obj.size,
                );
            });
            let object = unsafe { dbind_create_imp(ty.as_ptr()) };
            unsafe { layout_dbind_obj_imp(inner.ptr.get(), object as _, ty.as_ptr()) };
            *inner.props.object_type.borrow_mut() = Some(ty);
            *inner.props.object.borrow_mut() = Some(object as _)
        });
    }

    /// Bind a field to a layout cell.
    pub fn dbind_cell(&self, col: u32, row: u32, field: &str) {
        let cell = unsafe { layout_cell(self.as_ptr(), col, row) };
        let field = CString::new(field).unwrap();
        self.inner(|layout| {
            if let Some(ty) = layout.props.object_type.borrow().as_ref() {
                dbind_struct(ty, |dbind| {
                    if let Some(field) = dbind.fields.borrow().get(&field) {
                        unsafe {
                            cell_dbind_imp(
                                cell,
                                dbind.ty.as_ptr(),
                                dbind.size,
                                field.name.as_ptr(),
                                field.ty.as_ptr(),
                                field.offset,
                                field.size,
                            )
                        };
                    }
                });
            }
        });
    }

    /// Check if the cell is empty.
    pub fn is_empty(&self, col: u32, row: u32) -> bool {
        let cell = unsafe { layout_cell(self.as_ptr(), col, row) };
        unsafe { cell_empty(cell) != 0 }
    }

    /// Activate or deactivate a cell.
    pub fn set_enabled(&self, col: u32, row: u32, enabled: bool) {
        let cell = unsafe { layout_cell(self.as_ptr(), col, row) };
        unsafe { cell_enabled(cell, enabled as _) }
    }

    /// Show or hide a cell.
    ///
    /// # Remarks
    /// If the cell contains a sublayout, the command will affect all controls recursively.
    pub fn set_visible(&self, col: u32, row: u32, visible: bool) {
        let cell = unsafe { layout_cell(self.as_ptr(), col, row) };
        unsafe { cell_visible(cell, visible as _) }
    }

    /// Set an inner margin.
    pub fn set_padding(&self, col: u32, row: u32, top: f32, right: f32, bottom: f32, left: f32) {
        let cell = unsafe { layout_cell(self.as_ptr(), col, row) };
        unsafe { cell_padding4(cell, top, right, bottom, left) }
    }
}

/// Define how controls are laid out in a layout.
pub trait LayoutControl {
    /// Insert the control to the layout
    fn insert_in_layout(self, layout: Layout, col: u32, row: u32);
}

macro_rules! impl_layout {
    ($type: ty, $func: ident) => {
        impl crate::gui::LayoutControl for $type {
            fn insert_in_layout(self, layout: Layout, col: u32, row: u32) {
                let control: $type = self.as_object();
                unsafe {
                    nappgui_sys::$func(layout.as_ptr(), control.as_ptr(), col, row);
                }
            }
        }
    };
}

impl_layout!(Layout, layout_layout);
impl_layout!(Button, layout_button);
impl_layout!(Combo, layout_combo);
impl_layout!(Edit, layout_edit);
impl_layout!(ImageView, layout_imageview);
impl_layout!(Label, layout_label);
impl_layout!(Panel, layout_panel);
impl_layout!(ListBox, layout_listbox);
impl_layout!(PopUp, layout_popup);
impl_layout!(Progress, layout_progress);
impl_layout!(Slider, layout_slider);
impl_layout!(SplitView, layout_splitview);
impl_layout!(TableView, layout_tableview);
impl_layout!(DateView, layout_dateview);
impl_layout!(TextView, layout_textview);
impl_layout!(UpDown, layout_updown);
impl_layout!(View, layout_view);
impl_layout!(WebView, layout_webview);

impl_layout!(Tabs, layout_tabs);
impl_layout!(Line, layout_line);

impl Layout {
    /// Get a `DateView` from a cell (`layout_get_dateview`).
    pub fn dateview(&self, col: u32, row: u32) -> Option<DateView> {
        assert!(col < self.ncols() && row < self.nrows());
        let p = unsafe { nappgui_sys::layout_get_dateview(self.as_ptr(), col, row) };
        if p.is_null() {
            None
        } else {
            Some(DateView::from_raw(p))
        }
    }
    /// Get a `DateView` through the `Cell` interface (`cell_dateview`).
    pub fn cell_dateview(&self, col: u32, row: u32) -> Option<DateView> {
        assert!(col < self.ncols() && row < self.nrows());
        let p = unsafe {
            nappgui_sys::cell_dateview(nappgui_sys::layout_cell(self.as_ptr(), col, row))
        };
        if p.is_null() {
            None
        } else {
            Some(DateView::from_raw(p))
        }
    }
    /// Get tabs from a cell (layout_get_tabs).
    pub fn tabs(&self, col: u32, row: u32) -> Option<Tabs> {
        assert!(col < self.ncols() && row < self.nrows());
        let p = unsafe { nappgui_sys::layout_get_tabs(self.as_ptr(), col, row) };
        if p.is_null() {
            None
        } else {
            Some(Tabs::from_raw(p))
        }
    }
    /// Get tabs through the Cell interface (cell_tabs).
    pub fn cell_tabs(&self, col: u32, row: u32) -> Option<Tabs> {
        assert!(col < self.ncols() && row < self.nrows());
        let p =
            unsafe { nappgui_sys::cell_tabs(nappgui_sys::layout_cell(self.as_ptr(), col, row)) };
        if p.is_null() {
            None
        } else {
            Some(Tabs::from_raw(p))
        }
    }
    /// Get a nested layout (layout_get_layout).
    pub fn sublayout(&self, col: u32, row: u32) -> Option<Layout> {
        assert!(col < self.ncols() && row < self.nrows());
        let p = unsafe { nappgui_sys::layout_get_layout(self.as_ptr(), col, row) };
        if p.is_null() {
            None
        } else {
            Some(Layout::from_raw(p))
        }
    }
    /// Obtain the bound C object (layout_dbind_get_obj).
    ///
    /// # Safety
    /// The registered C type must match T; the pointer remains owned by the layout.
    /// Do not dereference after rebinding or destruction, or alias mutable accesses.
    pub unsafe fn dbind_object<T>(&self, ty: &std::ffi::CStr) -> *mut T {
        unsafe { nappgui_sys::layout_dbind_get_obj_imp(self.as_ptr(), ty.as_ptr()) as *mut T }
    }
    /// Refresh controls bound to a registered field (layout_dbind_update).
    pub fn dbind_update(&self, field: &str) {
        let field = CString::new(field).unwrap();
        self.inner(|inner| {
            let ty = inner
                .props
                .object_type
                .borrow()
                .clone()
                .expect("layout is not bound");
            dbind_struct(&ty, |dbind| {
                let fields = dbind.fields.borrow();
                let f = fields.get(&field).expect("unknown binding field");
                unsafe {
                    nappgui_sys::layout_dbind_update_imp(
                        self.as_ptr(),
                        ty.as_ptr(),
                        dbind.size,
                        f.name.as_ptr(),
                        f.ty.as_ptr(),
                        f.offset,
                        f.size,
                    )
                }
            })
            .expect("unregistered binding type");
        });
    }
}

fn binding_listener(id: usize) -> *mut nappgui_sys::Listener {
    extern "C" fn shim(obj: *mut std::ffi::c_void, e: *mut nappgui_sys::Event) {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let f = crate::gui::global_object(obj as usize, |inner: &LayoutInner| {
                inner.props.on_binding_change.borrow().clone()
            });
            if let Some(Some(f)) = f {
                let event = crate::core::Event::new(e);
                let result = f(&event);
                unsafe {
                    event.result(result);
                }
            }
        }));
    }
    let installed = crate::gui::global_object(id, |inner: &LayoutInner| {
        inner.props.on_binding_change.borrow().is_some()
    })
    .unwrap_or(false);
    if installed {
        unsafe { nappgui_sys::listener_imp(id as *mut _, Some(shim)) }
    } else {
        std::ptr::null_mut()
    }
}
impl Layout {
    /// Bind a registered type and receive EvBind events. Return false to reject changes.
    /// The handler may inspect fields through Event::binding_modified.
    pub fn dbind_with_handler<F: Fn(&crate::core::Event) -> bool + 'static>(
        &self,
        ty: &str,
        handler: F,
    ) {
        self.inner(|inner| {
            assert!(
                inner.props.object_type.borrow().is_none(),
                "layout is already bound"
            );
            *inner.props.on_binding_change.borrow_mut() = Some(std::rc::Rc::new(handler));
        });
        self.dbind(ty);
    }
}
