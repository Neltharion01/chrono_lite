#![no_std]

//! Tiny libc-based [`chrono`](https://docs.rs/chrono) replacement

use core::ffi::{c_int, c_long, c_char};

/// 64-bit signed integer that represents a Unix timestamp
#[allow(non_camel_case_types)]
pub type time_t = i64;

/// Broken-down time structure
#[repr(C)]
#[derive(Debug, Clone, Copy)]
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
    /// Seconds East of UTC
    pub tm_gmtoff: c_long,
    /// Timezone abbreviation
    pub tm_zone: *const c_char,
}

mod sys {
    use super::{Tm, time_t};
    unsafe extern "C" {
        pub fn time(tloc: *mut time_t) -> time_t;
        #[cfg(windows)]
        pub fn gmtime(timep: *const time_t) -> *mut Tm;
        #[cfg(unix)]
        pub fn gmtime_r(timep: *const time_t, result: *mut Tm) -> *mut Tm;
        #[cfg(windows)]
        pub fn localtime(timep: *const time_t) -> *mut Tm;
        #[cfg(unix)]
        pub fn localtime_r(timep: *const time_t, result: *mut Tm) -> *mut Tm;
    }
}

/// Retrieves current system time as a Unix timestamp
pub fn time() -> time_t {
    unsafe { sys::time(core::ptr::null_mut()) }
}

/// Converts provided unix timestamp into broken-down [`Tm`] struct, using GMT timezone
///
/// Returns None on overflows, or (on windows) when timestamp is larger than `23:59:59, December 31, 3000, UTC`
pub fn gmtime(time: time_t) -> Option<Tm> {
    #[cfg(windows)] unsafe {
        let ret = sys::gmtime(&time as *const time_t);
        if ret.is_null() { return None; }
        return Some(*ret);
    }

    #[cfg(unix)] unsafe {
        let mut tm = core::mem::MaybeUninit::uninit();
        let ret = sys::gmtime_r(&time as *const time_t, tm.as_mut_ptr());
        if ret.is_null() { return None; }
        return Some(tm.assume_init());
    };
}

/// Same as [`gmtime`], but uses local timezone
pub fn localtime(time: time_t) -> Option<Tm> {
    #[cfg(windows)] unsafe {
        let ret = sys::localtime(&time as *const time_t);
        if ret.is_null() { return None; }
        return Some(*ret);
    }

    #[cfg(unix)] unsafe {
        let mut tm = core::mem::MaybeUninit::uninit();
        let ret = sys::localtime_r(&time as *const time_t, tm.as_mut_ptr());
        if ret.is_null() { return None; }
        return Some(tm.assume_init());
    };
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test_httpdate() {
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
}
