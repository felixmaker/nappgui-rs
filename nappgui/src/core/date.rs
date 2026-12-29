use std::ffi::{CStr, CString};

use crate::types::{Month, WeekDay};

/// Represents a calendar date and time (`Date`).
///
/// Corresponds to `<core/date.h>` in NAppGUI.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Date {
    /// Year (signed 16-bit integer).
    pub year: i16,
    /// Month of the year (`1..=12`).
    pub month: u8,
    /// Day of the week (`0..=6`, Sunday = 0).
    pub wday: u8,
    /// Day of the month (`1..=31`).
    pub mday: u8,
    /// Hour (`0..=23`).
    pub hour: u8,
    /// Minute (`0..=59`).
    pub minute: u8,
    /// Second (`0..=59`).
    pub second: u8,
}

impl From<nappgui_sys::Date> for Date {
    fn from(d: nappgui_sys::Date) -> Self {
        Self {
            year: d.year,
            month: d.month,
            wday: d.wday,
            mday: d.mday,
            hour: d.hour,
            minute: d.minute,
            second: d.second,
        }
    }
}

impl From<Date> for nappgui_sys::Date {
    fn from(d: Date) -> Self {
        Self {
            year: d.year,
            month: d.month,
            wday: d.wday,
            mday: d.mday,
            hour: d.hour,
            minute: d.minute,
            second: d.second,
        }
    }
}

impl Date {
    /// Returns the null date sentinel (`kDATE_NULL`).
    pub fn null() -> Self {
        unsafe { nappgui_sys::kDATE_NULL.into() }
    }

    /// Returns the current system date and time (`date_system`).
    pub fn system() -> Self {
        unsafe { nappgui_sys::date_system().into() }
    }

    /// Builds a `Date` from explicit calendar components (`date_pack`).
    pub fn pack(year: i16, month: u8, mday: u8, hour: u8, minute: u8, second: u8) -> Self {
        unsafe { nappgui_sys::date_pack(year, month, mday, hour, minute, second).into() }
    }

    /// Creates a `Date` from a day count (`date_from_days`).
    pub fn from_days(days: i32) -> Self {
        unsafe { nappgui_sys::date_from_days(days).into() }
    }

    /// Parses a date string according to the given format (`date_from_format`).
    ///
    /// Returns `Ok(date)` on success, or `Err(errpos)` with the position where parsing failed.
    pub fn from_format(str_: &str, format: &str) -> Result<Self, u32> {
        let str_ = CString::new(str_).unwrap();
        let format = CString::new(format).unwrap();
        let mut errpos = 0u32;
        let date: Date = unsafe {
            nappgui_sys::date_from_format(str_.as_ptr(), format.as_ptr(), &mut errpos).into()
        };
        if date.is_null() {
            Err(errpos)
        } else {
            Ok(date)
        }
    }

    /// Returns `true` if this date is the null date (`date_is_null`).
    pub fn is_null(&self) -> bool {
        let raw: nappgui_sys::Date = (*self).into();
        unsafe { nappgui_sys::date_is_null(&raw) != 0 }
    }

    /// Returns `true` if this date represents a valid calendar date (`date_is_valid`).
    pub fn is_valid(&self) -> bool {
        let raw: nappgui_sys::Date = (*self).into();
        unsafe { nappgui_sys::date_is_valid(&raw) != 0 }
    }

    /// Returns the weekday for this date (`date_weekday`), or `None` if invalid.
    pub fn weekday(&self) -> Option<WeekDay> {
        if !self.is_valid() {
            return None;
        }
        let raw: nappgui_sys::Date = (*self).into();
        let wday = unsafe { nappgui_sys::date_weekday(&raw) };
        WeekDay::try_from(wday).ok()
    }

    /// Returns `true` if `year` is a leap year (`date_is_leap`).
    pub fn is_leap(year: i16) -> bool {
        unsafe { nappgui_sys::date_is_leap(year) != 0 }
    }

    /// Returns the number of days in `month` for the given `year` (`date_month_days`).
    pub fn month_days(year: i16, month: Month) -> u8 {
        unsafe { nappgui_sys::date_month_days(year, month as _) }
    }

    /// Converts this date to a day count (`date_to_days`).
    pub fn to_days(&self) -> i32 {
        let raw: nappgui_sys::Date = (*self).into();
        unsafe { nappgui_sys::date_to_days(&raw) }
    }

    /// Formats this date using the provided format string (`date_format`).
    pub fn format(&self, format: &str) -> String {
        let raw: nappgui_sys::Date = (*self).into();
        let format = CString::new(format).unwrap();
        unsafe {
            let mut s = nappgui_sys::date_format(&raw, format.as_ptr());
            let out = CStr::from_ptr(nappgui_sys::tc(s))
                .to_string_lossy()
                .into_owned();
            nappgui_sys::str_destroy(&mut s);
            out
        }
    }
}
