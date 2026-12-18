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
    pwc: &mut char32_t,
    s: *const libc::c_char,
    n: usize,
    ps: &mut mbstate_t,
) -> usize {
    let mut s = s;
    let mut n = n;
    if s.is_null() {
        s = b"\0" as *const u8 as *const libc::c_char;
        n = 1;
    }

    let mut ps = ps;
    let mut internal_state_val: mbstate_t;
    if ps as *mut mbstate_t == std::ptr::null_mut() {
        internal_state_val = unsafe { internal_state };
        ps = &mut internal_state_val;
    }

    let ret = unsafe { mbrtoc32(pwc, s, n.try_into().unwrap(), ps) };

    if ret < ((-(3 as i32) as usize)).try_into().unwrap() && unsafe { mbsinit(ps) } == 0 {
        mbszero(ps);
    }

    if ret == ((-(3 as i32) as usize)).try_into().unwrap() {
        unsafe { abort() };
    }

    if (-(2 as i32) as usize) <= ret.try_into().unwrap() && n != 0 && !unsafe { hard_locale(0) } {
        if pwc as *mut char32_t != std::ptr::null_mut() {
            unsafe {
                *pwc = *s as libc::c_uchar as char32_t;
            }
        }
        return 1;
    }

    ret.try_into().unwrap()
}
