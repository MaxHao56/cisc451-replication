use ::libc;
extern "C" {
    fn mbrtoc32(
        __pc32: *mut char32_t,
        __s: *const libc::c_char,
        __n: size_t,
        __p: *mut mbstate_t,
    ) -> size_t;
}
pub type size_t = libc::c_ulong;
pub type __uint32_t = libc::c_uint;
pub type __uint_least32_t = __uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __mbstate_t {
    pub __count: libc::c_int,
    pub __value: C2RustUnnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub __wch: libc::c_uint,
    pub __wchb: [libc::c_char; 4],
}
pub type mbstate_t = __mbstate_t;
pub type char32_t = __uint_least32_t;
pub type wint_t = libc::c_uint;
pub type C2RustUnnamed_0 = libc::c_uint;
pub const MCEL_LEN_MAX: C2RustUnnamed_0 = 4;
pub type C2RustUnnamed_1 = libc::c_uint;
pub const MCEL_CHAR_MAX: C2RustUnnamed_1 = 1114111;
pub type C2RustUnnamed_2 = libc::c_uint;
pub const MCEL_ERR_MIN: C2RustUnnamed_2 = 128;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mcel_t {
    pub ch: char32_t,
    pub err: libc::c_uchar,
    pub len: libc::c_uchar,
}
pub type C2RustUnnamed_3 = libc::c_uint;
pub const MCEL_ERR_SHIFT: C2RustUnnamed_3 = 14;
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn mcel_scanz(p: *const libc::c_char) -> mcel_t {
    mcel_scant(p, 0)
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn mcel_scant(p: *const libc::c_char, terminator: libc::c_char) -> mcel_t {
    let c = unsafe { *p };
    unsafe {
        if mcel_isbasic(c) {
            return mcel_ch(c as char32_t, 1);
        }
    }

    let mut lim = unsafe { p.offset(1) };
    let mut i = 0;
    while i < MCEL_LEN_MAX - 1 {
        lim = unsafe { lim.offset(((*lim as libc::c_int != terminator as libc::c_int) as isize)) };
        i += 1;
    }

    mcel_scan(p, lim)
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn mcel_scan(p: *const libc::c_char, lim: *const libc::c_char) -> mcel_t {
    let c = unsafe { *p };
    unsafe {
        if mcel_isbasic(c) {
            return mcel_ch(c as char32_t, 1);
        }
    }

    let mut mbs = mbstate_t {
        __count: 0,
        __value: C2RustUnnamed { __wch: 0 },
    };

    let mut ch: char32_t = 0;
    let len = unsafe {
        mbrtoc32(
            &mut ch,
            p,
            lim.offset_from(p) as libc::c_long as size_t,
            &mut mbs,
        )
    };

    if (usize::MAX / 2) < len.try_into().unwrap() {
        unsafe { return mcel_err(c as u8) };
    }

    mcel_ch(ch, len)
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn mcel_isbasic(c: i8) -> bool {
    (0 <= c as i32 && (c as i32) < MCEL_ERR_MIN as i32) as i32 as i64 != 0
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn mcel_tocmp(
    to: fn(wint_t) -> wint_t,
    c1: mcel_t,
    c2: mcel_t,
) -> i32 {
    let cmp = mcel_cmp(c1, c2);
    if (c1.err as i32 - c2.err as i32 | (cmp == 0) as i32) as i64 != 0 {
        return cmp;
    }
    let ch1 = to(c1.ch) as i32;
    let ch2 = to(c2.ch) as i32;
    ch1 - ch2
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn mcel_cmp(c1: mcel_t, c2: mcel_t) -> i32 {
    let ch1 = c1.ch as i32;
    let ch2 = c2.ch as i32;
    (c1.err as i32 - c2.err as i32) * ((1 as i32) << MCEL_ERR_SHIFT as i32) + (ch1 - ch2)
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn mcel_err(err: u8) -> mcel_t {
    assert!(MCEL_ERR_MIN as i32 <= err as i32);
    mcel_t {
        ch: 0,
        err,
        len: 1,
    }
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn mcel_ch(ch: char32_t, len: size_t) -> mcel_t {
    assert!(len > 0);
    assert!(len <= MCEL_LEN_MAX as size_t);
    assert!(ch <= MCEL_CHAR_MAX as char32_t);

    mcel_t {
        ch,
        err: 0,
        len: len as u8,
    }
}
