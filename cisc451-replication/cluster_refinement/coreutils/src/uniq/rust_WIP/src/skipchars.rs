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
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn skip_buf_matching(
    buf: *const libc::c_char,
    lim: *const libc::c_char,
    predicate: fn(mcel_t) -> bool,
    ok: bool,
) -> *mut libc::c_char {
    let mut s = buf;
    unsafe {
        while s < lim {
            let g = mcel_scan(s, lim);
            if predicate(g) != ok {
                break;
            }
            s = s.offset(g.len as libc::c_int as isize);
        }
    }
    s as *mut libc::c_char
}
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn skip_str_matching(
    str: *const libc::c_char,
    predicate: fn(mcel_t) -> bool,
    ok: bool,
) -> *mut libc::c_char {
    let mut s = str;
    unsafe {
        while *s as libc::c_int != 0 {
            let g = mcel_scanz(s);
            if predicate(g) != ok {
                break;
            }
            s = s.offset(g.len as libc::c_int as isize);
        }
    }
    s as *mut libc::c_char
}
#[inline]
fn mcel_scanz(p: *const libc::c_char) -> mcel_t {
    unsafe { mcel_scant(p, 0) }
}
#[inline]
fn mcel_scant(p: *const i8, terminator: i8) -> mcel_t {
    unsafe {
        if mcel_isbasic(*p) {
            return mcel_ch(*p as u8 as char, 1);
        }

        let mut lim = p.offset(1);
        let mut i = 0;
        while i < MCEL_LEN_MAX as i32 - 1 {
            lim = lim.offset(((*lim as i32 != terminator as i32) as i32) as isize);
            i += 1;
        }

        mcel_scan(p, lim)
    }
}
#[inline]
fn mcel_scan(p: *const i8, lim: *const i8) -> mcel_t {
    let c = unsafe { *p };
    unsafe {
        if mcel_isbasic(c) {
            return mcel_ch(c as u8 as char, 1);
        }

        let mut mbs = mbstate_t {
            __count: 0,
            __value: C2RustUnnamed { __wch: 0 },
        };

        let mut ch: char32_t = 0;
        let len = {
            mbrtoc32(
                &mut ch,
                p,
                (lim.offset_from(p) as libc::c_long as usize).try_into().unwrap(),
                &mut mbs,
            )
        };

        if (usize::MAX / 2) < len.try_into().unwrap() {
            return mcel_err(c as u8);
        }

        mcel_ch(char::from_u32(ch).unwrap(), len.try_into().unwrap())
    }
}
#[inline]
fn mcel_isbasic(c: i8) -> bool {
    (0 <= c as i32 && (c as i32) < MCEL_ERR_MIN as i32)
}
#[inline]
fn mcel_err(err: u8) -> mcel_t {
    assert!(MCEL_ERR_MIN as i32 <= err as i32);
    mcel_t {
        ch: 0,
        err,
        len: 1,
    }
}
#[inline]
fn mcel_ch(ch: char, len: usize) -> mcel_t {
    assert!(len > 0);
    assert!(len <= MCEL_LEN_MAX as usize);
    assert!(ch as u32 <= MCEL_CHAR_MAX as u32);

    mcel_t {
        ch: ch as u32,
        err: 0,
        len: len as u8,
    }
}
