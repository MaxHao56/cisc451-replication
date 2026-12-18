use ::libc;
extern "C" {
    fn memset(
        _: *mut libc::c_void,
        _: libc::c_int,
        _: libc::c_ulong,
    ) -> *mut libc::c_void;
    fn mbrtoc32(
        __pc32: *mut char32_t,
        __s: *const libc::c_char,
        __n: size_t,
        __p: *mut mbstate_t,
    ) -> size_t;
    fn mbsinit(__ps: *const mbstate_t) -> libc::c_int;
    fn abort() -> !;
    fn hard_locale(category: libc::c_int) -> bool;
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
#[inline]
fn mbszero(ps: &mut mbstate_t) {
    unsafe {
        memset(
            ps as *mut mbstate_t as *mut libc::c_void,
            0,
            std::mem::size_of::<mbstate_t>() as libc::c_ulong,
        );
    }
}
static mut internal_state: mbstate_t = mbstate_t {
    __count: 0,
    __value: C2RustUnnamed { __wch: 0 },
};
#[no_mangle]
pub fn rpl_mbrtoc32(
    mut pwc: Option<&mut char32_t>,
    s: Option<&libc::c_char>,
    n: size_t,
    ps: Option<&mut mbstate_t>,
) -> size_t {
    let mut s = s;
    let mut n = n;
    let mut ps = ps;
    if s.is_none() {
        let null_char: *const libc::c_char = b"\0" as *const u8 as *const libc::c_char;
        s = Some(unsafe { &*null_char });
        n = 1;
    }

    let mut internal_state_val: mbstate_t;
    let ps_mut = match ps {
        Some(p) => p,
        None => {
            internal_state_val = unsafe { std::mem::zeroed() };
            &mut internal_state_val
        }
    };

    let pwc_ptr = match pwc.as_deref_mut() {
        Some(p) => p as *mut char32_t,
        None => std::ptr::null_mut(),
    };

    let s_ptr = unsafe { s.unwrap() as *const libc::c_char };

    let ret = unsafe { mbrtoc32(pwc_ptr, s_ptr, n, ps_mut) };

    if ret < (-(3 as i32) as size_t) {
        unsafe {
            if mbsinit(ps_mut) == 0 {
                mbszero(ps_mut);
            }
        }
    }

    if ret == (-(3 as i32) as size_t) {
        unsafe {
            abort();
        }
    }

    if (-(2 as i32) as size_t) <= ret && n != 0 {
        unsafe {
            if !hard_locale(0) {
                if let Some(pwc_mut) = pwc.as_mut() {
                    unsafe { **pwc_mut = *s.unwrap() as libc::c_uchar as char32_t };
                }
                return 1;
            }
        }
    }

    return ret;
}
