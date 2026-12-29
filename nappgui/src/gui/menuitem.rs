use std::{cell::RefCell, ffi::CStr, rc::Rc};

use crate::{
    draw_2d::Image,
    gui::{define_object, event::MenuEvent, listener, Callback, Menu},
    types::{GuiState, KeyCode, ModifierKey},
};

use nappgui_sys::{
    menuitem_OnClick, menuitem_create, menuitem_enabled, menuitem_get_enabled, menuitem_get_image,
    menuitem_get_separator, menuitem_get_state, menuitem_get_text, menuitem_get_visible, menuitem_image, menuitem_key,
    menuitem_separator, menuitem_state, menuitem_submenu, menuitem_text, menuitem_visible,
};

#[derive(Default)]
pub(crate) struct MenuItemProps {
    on_click: Callback<MenuEvent>,
    submenu: RefCell<Option<Menu>>,
}

define_object!(MenuItem, MenuItemInner, MenuItem, MenuItemProps);

impl MenuItem {
    /// Creates a new menu item (`menuitem_create`).
    pub fn new() -> Self {
        unsafe { Self::from_raw(menuitem_create()) }
    }

    /// Creates a menu separator item (`menuitem_separator`).
    pub fn new_separator() -> Self {
        unsafe { Self::from_raw(menuitem_separator()) }
    }

    /// Sets the click event handler (`menuitem_OnClick`).
    pub fn on_click<F>(&self, callback: F)
    where
        F: Fn(&MenuEvent) + 'static,
    {
        self.inner(|inner| *inner.props.on_click.borrow_mut() = Some(Rc::new(callback)));

        let listener = listener!(self.as_ptr(), MenuItemInner, on_click(MenuEvent));
        unsafe { menuitem_OnClick(self.as_ptr(), listener) };
    }

    /// Enables or disables the menu item (`menuitem_enabled`).
    pub fn set_enabled(&self, enabled: bool) {
        unsafe { menuitem_enabled(self.as_ptr(), enabled as _) };
    }

    /// Shows or hides the menu item (`menuitem_visible`).
    pub fn set_visible(&self, visible: bool) {
        unsafe { menuitem_visible(self.as_ptr(), visible as _) };
    }

    /// Sets the display text of the menu item (`menuitem_text`).
    pub fn set_text(&self, text: &str) {
        let text = std::ffi::CString::new(text).unwrap();
        unsafe { menuitem_text(self.as_ptr(), text.as_ptr()) };
    }

    /// Sets the icon displayed next to the menu item (`menuitem_image`).
    pub fn set_image(&self, image: &Image) {
        unsafe { menuitem_image(self.as_ptr(), image.as_ptr()) };
    }

    /// Assigns a keyboard shortcut to activate the menu item (`menuitem_key`).
    pub fn set_key(&self, key: KeyCode, modifiers: ModifierKey) {
        unsafe { menuitem_key(self.as_ptr(), key.into(), modifiers.bits() as u32) };
    }

    /// Attaches a drop-down submenu to this item (`menuitem_submenu`).
    ///
    /// # Panics
    /// Panics if this item already has a submenu attached.
    pub fn set_submenu(&self, menu: Menu) {
        self.inner(|inner| {
            assert!(
                inner.props.submenu.borrow().is_none(),
                "MenuItem already has a submenu attached"
            );
        });
        let mut menu_ptr = menu.as_ptr();
        unsafe { menuitem_submenu(self.as_ptr(), &mut menu_ptr) };
        menu.set_c_managed(true); // Avoid double leak from C
        self.inner(|inner| *inner.props.submenu.borrow_mut() = Some(menu));
    }

    /// Sets the check state of the menu item (`menuitem_state`).
    pub fn set_state(&self, state: GuiState) {
        unsafe { menuitem_state(self.as_ptr(), state as _) };
    }

    /// Returns the item's text (`menuitem_get_text`), or an empty string if null.
    pub fn text(&self) -> String {
        let text = unsafe { menuitem_get_text(self.as_ptr()) };
        if text.is_null() {
            return String::new();
        }
        unsafe { CStr::from_ptr(text).to_string_lossy().into_owned() }
    }

    /// Returns a cloned copy of the item's icon (`menuitem_get_image`), if any.
    pub fn image(&self) -> Option<Image> {
        let image = unsafe { menuitem_get_image(self.as_ptr()) };
        if image.is_null() {
            None
        } else {
            Some(unsafe { Image::from_raw_cloned(image) })
        }
    }

    /// Returns `true` if the item is a separator (`menuitem_get_separator`).
    pub fn is_separator(&self) -> bool {
        (unsafe { menuitem_get_separator(self.as_ptr()) } != 0)
    }

    /// Returns `true` if the item is enabled (`menuitem_get_enabled`).
    pub fn is_enabled(&self) -> bool {
        (unsafe { menuitem_get_enabled(self.as_ptr()) } != 0)
    }

    /// Returns `true` if the item is visible (`menuitem_get_visible`).
    pub fn is_visible(&self) -> bool {
        (unsafe { menuitem_get_visible(self.as_ptr()) } != 0)
    }

    /// Returns the item's check state (`menuitem_get_state`).
    pub fn state(&self) -> GuiState {
        let state = unsafe { menuitem_get_state(self.as_ptr()) };
        GuiState::try_from(state).unwrap()
    }

    /// Returns the submenu attached via [`MenuItem::set_submenu`], if any.
    ///
    /// Note: submenus attached solely from C are not tracked here.
    pub fn submenu(&self) -> Option<Menu> {
        self.inner(|inner| inner.props.submenu.borrow().clone())?
    }
}
