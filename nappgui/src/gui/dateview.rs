use std::ffi::CString;
use std::rc::Rc;

use nappgui_sys::{
    dateview_OnSelect, dateview_create, dateview_first_wday, dateview_font, dateview_get_font,
    dateview_month_names, dateview_now, dateview_select, dateview_selected, dateview_wday_names,
};

use crate::{
    core::Date,
    draw_2d::Font,
    gui::{define_object, event::DateEvent, listener, Callback},
    types::WeekDay,
};

#[derive(Default)]
pub(crate) struct DateViewProps {
    on_select: Callback<DateEvent>,
}

define_object!(DateView, DateViewInner, DateView, DateViewProps);

impl DateView {
    /// Creates a new calendar date view control (`dateview_create`).
    pub fn new() -> Self {
        let view = unsafe { dateview_create() };
        Self::from_raw(view)
    }

    /// Sets an event handler called when the user selects a date (`dateview_OnSelect`).
    ///
    /// Receives a [`DateEvent`] containing the newly selected [`Date`].
    pub fn set_on_select_handler<F>(&self, callback: F)
    where
        F: Fn(&DateEvent) + 'static,
    {
        self.inner(|inner| *inner.props.on_select.borrow_mut() = Some(Rc::new(callback)));
        let listener = listener!(self.as_ptr(), DateViewInner, on_select(DateEvent));
        unsafe { dateview_OnSelect(self.as_ptr(), listener) };
    }

    /// Sets the font used by the calendar control (`dateview_font`).
    pub fn set_font(&self, font: &Font) {
        unsafe { dateview_font(self.as_ptr(), font.as_ptr()) };
    }

    /// Sets the first day of the week displayed by the calendar (`dateview_first_wday`).
    pub fn set_first_weekday(&self, wday: WeekDay) {
        unsafe { dateview_first_wday(self.as_ptr(), wday as _) };
    }

    /// Sets custom month names (January..December), or restores locale defaults when `None`
    /// (`dateview_month_names`).
    pub fn set_month_names(&self, names: Option<&[&str; 12]>) {
        match names {
            Some(names) => {
                let cstrings: Vec<CString> =
                    names.iter().map(|s| CString::new(*s).unwrap()).collect();
                let mut ptrs: [*const libc::c_char; 12] =
                    std::array::from_fn(|i| cstrings[i].as_ptr());
                unsafe { dateview_month_names(self.as_ptr(), ptrs.as_mut_ptr()) };
            }
            None => unsafe { dateview_month_names(self.as_ptr(), std::ptr::null_mut()) },
        }
    }

    /// Sets custom weekday names (Sunday..Saturday), or restores locale defaults when `None`
    /// (`dateview_wday_names`).
    pub fn set_weekday_names(&self, names: Option<&[&str; 7]>) {
        match names {
            Some(names) => {
                let cstrings: Vec<CString> =
                    names.iter().map(|s| CString::new(*s).unwrap()).collect();
                let mut ptrs: [*const libc::c_char; 7] =
                    std::array::from_fn(|i| cstrings[i].as_ptr());
                unsafe { dateview_wday_names(self.as_ptr(), ptrs.as_mut_ptr()) };
            }
            None => unsafe { dateview_wday_names(self.as_ptr(), std::ptr::null_mut()) },
        }
    }

    /// Sets the reference "today" date highlighted by the calendar (`dateview_now`).
    pub fn set_now(&self, date: &Date) {
        let raw: nappgui_sys::Date = (*date).into();
        unsafe { dateview_now(self.as_ptr(), &raw) };
    }

    /// Selects a date in the calendar, or clears selection when given [`Date::null()`]
    /// (`dateview_select`).
    pub fn select(&self, date: &Date) {
        let raw: nappgui_sys::Date = (*date).into();
        unsafe { dateview_select(self.as_ptr(), &raw) };
    }

    /// Returns the currently selected date, or [`Date::null()`] if none is selected
    /// (`dateview_selected`).
    pub fn selected(&self) -> Date {
        unsafe { dateview_selected(self.as_ptr()).into() }
    }

    /// Returns the font currently used by the calendar control (`dateview_get_font`).
    pub fn font(&self) -> Option<Font> {
        let ptr = unsafe { dateview_get_font(self.as_ptr()) };
        if ptr.is_null() {
            None
        } else {
            Some(unsafe { Font::from_raw_cloned(ptr) })
        }
    }
}
