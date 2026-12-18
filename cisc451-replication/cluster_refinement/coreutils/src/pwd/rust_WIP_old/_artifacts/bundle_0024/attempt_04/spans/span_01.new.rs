pub unsafe extern "C" fn rpl_mbrtoc32(
    mut pwc: *mut char32_t,
    mut s: *const libc::c_char,
    mut n: size_t,
    mut ps: *mut mbstate_t,
) -> size_t {
    if s.is_null() {
        pwc = std::ptr::null_mut();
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
    if ((-(2 as libc::c_int) as size_t) as u64..=usize::MAX as u64).contains(&(ret as u64)) && n != 0 as libc::c_int as libc::c_ulong
        && !hard_locale(0 as libc::c_int)
    {
        if !pwc.is_null() {
            *pwc = *s as libc::c_uchar as char32_t;
        }
        return 1 as libc::c_int as size_t;
    }
    return ret;
}