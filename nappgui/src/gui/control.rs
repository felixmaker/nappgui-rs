use crate::gui::*;

/// Opaque handle to a generic NAppGUI control (`GuiControl`).
///
/// Use the `as_*` methods to downcast to a concrete control type when the underlying
/// widget matches that type.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Control {
    inner: *mut nappgui_sys::GuiControl,
}

impl Control {
    pub(crate) fn from_raw(inner: *mut nappgui_sys::GuiControl) -> Self {
        assert!(!inner.is_null());
        Self { inner }
    }

    pub(crate) fn as_ptr(&self) -> *mut nappgui_sys::GuiControl {
        self.inner
    }
}

macro_rules! impl_control {
    ($type:ident, $func:ident, $nappgui_func:ident) => {
        impl crate::gui::AsObject<Control> for $type {
            fn as_object(self) -> Control {
                Control::from_raw(self.as_ptr().cast())
            }
        }

        impl Control {
            #[doc = concat!("Downcasts this control to a [`", stringify!($type), "`] (`", stringify!($nappgui_func), "`), returning `None` if it is not of that type.")]
            pub fn $func(&self) -> Option<$type> {
                let control = unsafe { nappgui_sys::$nappgui_func(self.as_ptr()) };
                if control.is_null() {
                    None
                } else {
                    Some($type::from_raw(control))
                }
            }
        }
    };
}

impl_control!(Button, as_button, guicontrol_button);
impl_control!(Combo, as_combo, guicontrol_combo);
impl_control!(Edit, as_edit, guicontrol_edit);
impl_control!(ImageView, as_imageview, guicontrol_imageview);
impl_control!(Label, as_label, guicontrol_label);
impl_control!(Panel, as_panel, guicontrol_panel);
impl_control!(ListBox, as_listbox, guicontrol_listbox);
impl_control!(PopUp, as_popup, guicontrol_popup);
impl_control!(Progress, as_progress, guicontrol_progress);
impl_control!(Slider, as_slider, guicontrol_slider);
impl_control!(SplitView, as_splitview, guicontrol_splitview);
impl_control!(TableView, as_tableview, guicontrol_tableview);
impl_control!(DateView, as_dateview, guicontrol_dateview);
impl_control!(TextView, as_textview, guicontrol_textview);
impl_control!(UpDown, as_updown, guicontrol_updown);
impl_control!(View, as_view, guicontrol_view);
impl_control!(WebView, as_webview, guicontrol_webview);
impl_control!(Line, as_line, guicontrol_line);

impl_control!(Tabs, as_tabs, guicontrol_tabs);

impl Control {
    /// Assigns an application-defined numeric tag (`guicontrol_tag`).
    pub fn set_tag(&self, tag: u32) {
        unsafe { nappgui_sys::guicontrol_tag(self.as_ptr(), tag) }
    }
    /// Returns the application-defined numeric tag (`guicontrol_get_tag`).
    pub fn tag(&self) -> u32 {
        unsafe { nappgui_sys::guicontrol_get_tag(self.as_ptr()) }
    }
}
