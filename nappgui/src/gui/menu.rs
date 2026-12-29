use std::cell::{Cell, RefCell};

use nappgui_sys::{
    menu_add_item, menu_count, menu_create, menu_del_item, menu_destroy, menu_ins_item, menu_is_menubar, menu_launch,
    menu_off_items, V2Df,
};

use crate::gui::{define_object, Window};

use super::MenuItem;

#[derive(Default)]
pub(crate) struct MenuProps {
    c_managed: Cell<bool>,
    items: RefCell<Vec<MenuItem>>,
}

define_object!(Menu, MenuInner, Menu, MenuProps);

impl Menu {
    pub(crate) fn set_c_managed(&self, managed: bool) {
        self.inner(|x| x.props.c_managed.set(managed));
    }

    pub(crate) fn destroy(&self) {
        self.inner(|inner| {
            if !inner.props.c_managed.get() {
                let mut menu = inner.ptr.get();
                unsafe { menu_destroy(&mut menu) };
                inner.ptr.set(menu);
            }
        });
    }
}

impl Menu {
    /// Creates an empty menu (`menu_create`).
    pub fn new() -> Self {
        unsafe { Self::from_raw(menu_create()) }
    }

    /// Appends a [`MenuItem`] to the end of the menu (`menu_add_item`).
    pub fn add_item(&self, item: MenuItem) {
        unsafe { menu_add_item(self.as_ptr(), item.as_ptr()) };
        self.inner(|inner| inner.props.items.borrow_mut().push(item));
    }

    /// Inserts a [`MenuItem`] at `index` (`menu_ins_item`).
    ///
    /// # Panics
    /// Panics if `index` exceeds the current number of tracked items.
    pub fn insert_item(&self, index: u32, item: MenuItem) {
        self.inner(|inner| {
            let len = inner.props.items.borrow().len();
            assert!((index as usize) <= len, "menu item index out of bounds");
        });
        unsafe { menu_ins_item(self.as_ptr(), index, item.as_ptr()) };
        self.inner(|inner| inner.props.items.borrow_mut().insert(index as _, item));
    }

    /// Removes and destroys the item at `index` (`menu_del_item`).
    ///
    /// Any submenu attached to the removed item is also destroyed recursively.
    ///
    /// # Panics
    /// Panics if `index` is out of bounds.
    pub fn delete_item(&self, index: u32) {
        let removed_id = self.inner(|inner| {
            let items = inner.props.items.borrow();
            assert!((index as usize) < items.len(), "menu item index out of bounds");
            items[index as usize].0
        });
        unsafe { menu_del_item(self.as_ptr(), index) };
        self.inner(|inner| {
            inner.props.items.borrow_mut().remove(index as _);
        });
        if let Some(id) = removed_id {
            crate::gui::global_object_remove(id);
        }
    }

    /// Displays the menu as a context/popup menu at screen coordinates `(x, y)` relative to `window` (`menu_launch`).
    pub fn launch(&self, window: &Window, x: f32, y: f32) {
        let position = V2Df { x, y };
        unsafe { menu_launch(self.as_ptr(), window.as_ptr(), position) };
    }

    /// Sets all items in the menu to `GuiState::Off` (`menu_off_items`).
    pub fn off_items(&self) {
        unsafe { menu_off_items(self.as_ptr()) };
    }

    /// Returns the number of items in the menu (`menu_count`).
    pub fn count(&self) -> usize {
        unsafe { menu_count(self.as_ptr()) as _ }
    }

    /// Returns the tracked [`MenuItem`] at `index`, if present in this wrapper's cache.
    ///
    /// Note: items added solely from C are not tracked here.
    pub fn get_item(&self, index: u32) -> Option<MenuItem> {
        self.inner(|inner| inner.props.items.borrow().get(index as usize).cloned())?
    }

    /// Returns `true` if this menu is currently installed as a menu bar (`menu_is_menubar`).
    pub fn is_menubar(&self) -> bool {
        (unsafe { menu_is_menubar(self.as_ptr()) }) != 0
    }

    /// Returns the underlying native menu handle (`menu_imp`).
    pub fn native(&self) -> *mut () {
        (unsafe { nappgui_sys::menu_imp(self.as_ptr() as _) }) as _
    }
}
