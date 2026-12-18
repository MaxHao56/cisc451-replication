


use std::cmp::Ordering;

use ::libc;
pub type __time_t = libc::c_long;
pub type __syscall_slong_t = libc::c_long;
pub type time_t = __time_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn make_timespec(s: i64, ns: i64) -> timespec {
    timespec { tv_sec: s, tv_nsec: ns as i64 }
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn timespec_cmp(a: timespec, b: timespec) -> i32 {
    match (a.tv_sec.cmp(&b.tv_sec), a.tv_nsec.cmp(&b.tv_nsec)) {
        (std::cmp::Ordering::Greater, _) => 2,
        (std::cmp::Ordering::Less, _) => -2,
        (std::cmp::Ordering::Equal, std::cmp::Ordering::Greater) => 1,
        (std::cmp::Ordering::Equal, std::cmp::Ordering::Less) => -1,
        (std::cmp::Ordering::Equal, std::cmp::Ordering::Equal) => 0,
    }
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn timespec_sign(a: timespec) -> i32 {
    match a.tv_sec.cmp(&0) {
        Ordering::Greater => 1,
        Ordering::Less => -1,
        Ordering::Equal => {
            if a.tv_nsec != 0 {
                1
            } else {
                0
            }
        }
    }
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn timespectod(a: timespec) -> f64 {
    a.tv_sec as f64 + a.tv_nsec as f64 / 1e9
}

