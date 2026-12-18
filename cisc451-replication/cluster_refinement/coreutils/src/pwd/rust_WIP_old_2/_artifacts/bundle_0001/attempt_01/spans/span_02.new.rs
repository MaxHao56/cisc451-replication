pub unsafe extern "C" fn rpl_mbrtoc32(
    mut pwc: *mut char32_t,
    mut s: *const libc::c_char,
    mut n: size_t,
    mut ps: *mut mbstate_t,
) -> size_t {
    let mut pwc = pwc;
    let mut s = s;
    let mut n = n;
    if s.is_null() {
        pwc = 0 as *mut char32_t;
        s = b"\0" as *const u8 as *const libc::c_char;
        n = 1 as libc::c_int as size_t;
    }
    if ps.is_null() {
        ps = &mut internal_state;
    }
    let mut ret: size_t = mbrtoc32(pwc, s, n, ps);
    if ret < (-(3 as libc::c_int) as size_t) && mbsinit(ps) == 0 {
        mbszero(ps);
    }
    if ret == (-(3 as libc::c_int) as size_t) {
        abort();
    }
    if (-(2 as libc::c_int) as size_t) <= ret && n != 0 as libc::c_int as libc::c_ulong
        && !hard_locale(0 as libc::c_int)
    {
        if !pwc.is_null() {
            *pwc = *s as libc::c_uchar as char32_t;
        }
 