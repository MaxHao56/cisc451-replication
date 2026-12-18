pub fn rpl_mbrtoc32(
    pwc: *mut char32_t,
    s: *const libc::c_char,
    n: size_t,
    ps: *mut mbstate_t,
) -> size_t {
    let mut s = s;
    let mut n = n;
    let mut ps = ps;

    if s.is_null() {
        unsafe {
            if !pwc.is_null() {
                *pwc = 0;
            }
        }
        s = b"\0" as *const u8 as *const libc::c_char;
        n = 1;
    }
    if ps.is_null() {
        ps = unsafe { &mut internal_state };
    }

    let ret: size_t = unsafe { mbrtoc32(pwc, s, n, ps) };

    if ret < (-(3 as libc::c_int) as size_t) && unsafe { mbsinit(ps) } == 0 {
        unsafe { mbszero(ps) };
    }

    if ret == (-(3 as libc::c_int) as size_t) {
 