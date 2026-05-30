#![no_std]
#![allow(clippy::needless_return)]

//! Tiny libc-based [`chrono`](https://docs.rs/chrono) replacement

use core::ffi::{c_int, c_long, c_char};

/// 64-bit signed integer that represents a Unix timestamp
#[allow(non_camel_case_types)]
pub type time_t = i64;

/// Broken-down time structure
#[repr(C)]
#[derive(Default, Debug, Clone, Copy)]
pub struct Tm {
    /// [0, 60] Seconds
    pub tm_sec: c_int,
    /// [0, 59] Minutes
    pub tm_min: c_int,
    /// [0, 23] Hour
    pub tm_hour: c_int,
    /// [1, 31] Day of the month
    pub tm_mday: c_int,
    /// [0, 11] Month (January = 0)
    pub tm_mon: c_int,
    /// Year minus 1900
    pub tm_year: c_int,
    /// [0, 6] Day of the week (Sunday = 0)
    pub tm_wday: c_int,
    /// [0, 365] Day of the year (Jan/01 = 0)
    pub tm_yday: c_int,
    /// Daylight savings flag
    pub tm_isdst: c_int,
    /// Seconds East of UTC (always 0 on Windows)
    pub tm_gmtoff: c_long,
    /// Timezone abbreviation (always null on Windows)
    pub tm_zone: *const c_char,
}

mod sys {
    use super::{Tm, time_t};

    unsafe extern "C" {
        pub fn time(tloc: *mut time_t) -> time_t;
    }

    #[cfg(unix)]
    unsafe extern "C" {
        pub fn gmtime_r(timep: *const time_t, result: *mut Tm) -> *mut Tm;
        pub fn localtime_r(timep: *const time_t, result: *mut Tm) -> *mut Tm;
        pub fn timegm(tm: *mut Tm) -> time_t;
    }

    #[cfg(windows)]
    unsafe extern "C" {
        /// Converts a time_t time value to a tm structure
        pub fn _gmtime64_s(tmDest: *mut Tm, sourceTime: *const time_t) -> i32;
        /// Converts a time value and corrects for the local time zone
        pub fn _localtime64_s(tmDest: *mut Tm, sourceTime: *const time_t) -> i32;
        /// Converts a UTC time represented by a struct tm to a UTC time represented by a time_t type
        pub fn _mkgmtime(timeptr: *mut Tm) -> time_t;
    }

    #[cfg(windows)]
    pub use _mkgmtime as timegm;
}

/// Retrieves current system time as a Unix timestamp
pub fn time() -> time_t {
    unsafe { sys::time(core::ptr::null_mut()) }
}

/// Converts provided unix timestamp into broken-down [`Tm`] struct, using GMT timezone
///
/// Returns None on overflows, or (on windows) when timestamp is larger than `23:59:59, December 31, 3000, UTC`
pub fn gmtime(time: time_t) -> Option<Tm> {
    let mut tm = Tm::default();

    #[cfg(windows)] unsafe {
        let ret = sys::_gmtime64_s(&mut tm, &time);
        if ret != 0 { return None; }
    }

    #[cfg(unix)] unsafe {
        let ret = sys::gmtime_r(&time, &mut tm);
        if ret.is_null() { return None; }
    };

    Some(tm)
}

/// Same as [`gmtime`], but uses local timezone
pub fn localtime(time: time_t) -> Option<Tm> {
    let mut tm = Tm::default();

    #[cfg(windows)] unsafe {
        let ret = sys::_localtime64_s(&mut tm, &time);
        if ret != 0 { return None; }
    }

    #[cfg(unix)] unsafe {
        let ret = sys::localtime_r(&time, &mut tm);
        if ret.is_null() { return None; }
    };

    Some(tm)
}

/// Convert broken-down [`Tm`] into a unix timestamp
///
/// Returns `None` on overflow, or (on windows) when it is out of range.
/// Range: from midnight, January 1, 1970, UTC to 23:59:59, December 31, 3000, UTC
pub fn timegm(mut tm: Tm) -> Option<time_t> {
    let ret = unsafe { sys::timegm(&mut tm) };
    if ret == -1 { return None; }
    Some(ret)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_gmtime() {
        let tm = gmtime(1740607859).unwrap();
        // 1740607859 = Wed 26 Feb 2025 22:10:59 GMT
        assert_eq!(3, tm.tm_wday);   // Wed
        assert_eq!(26, tm.tm_mday);
        assert_eq!(1, tm.tm_mon);    // 26 Feb
        assert_eq!(125, tm.tm_year); // 2025
        assert_eq!(22, tm.tm_hour);
        assert_eq!(10, tm.tm_min);
        assert_eq!(59, tm.tm_sec);   // 22:10:59
    }

    #[test]
    fn test_timegm() {
        let tm = Tm {
            tm_year: 2026 - 1900,
            tm_mon: 0,
            tm_mday: 3,
            tm_hour: 23,
            tm_min: 6,
            tm_sec: 46,
            ..Default::default()
        };
        assert_eq!(1767481606, timegm(tm).unwrap());

        // An edge case
        // When timestamp equals to -1, it will return error, since it is equal to the error retuen value
        // Microsoft solved that inconsistency by properly defining value bounds which their function can return
        // On Linux, you have to compare errno with EOVERFLOW. This fix is not implemented in chrono_lite
        // Anyways, never treat overflow as crash especially when such values can be hand crafted. Write `.unwrap_or(0)` instead of unwrap/expect
        let tm = Tm {
            tm_year: 1970 - 1900,
            tm_mon: 0,
            tm_mday: 1,
            tm_hour: 0,
            tm_min: 0,
            tm_sec: -1,
            ..Default::default()
        };
        // Should have returned Some(-1) instead...
        assert_eq!(None, timegm(tm));
    }
}
