unsafe extern "C" fn mcel_scant(
    p: *const libc::c_char,
    terminator: libc::c_char,
) -> mcel_t {
    if mcel_isbasic(*p) {
        return mcel_ch(*p as char32_t, 1);
    }
    let mut lim: *const libc::c_char = p.offset(1);
    let mut i: libc::c_int = 0;
    while i < MCEL_LEN_MAX as libc::c_int - 1 {
        lim = lim.offset(((*lim as libc::c_int != terminator as libc::c_int) as libc::c_int) as isize);
        i += 1;
    }
    return mcel_scan(p, lim);
}
#[inline]
unsafe extern "C" fn mcel_scan(
    mut p: *const libc::c_char,
    mut lim: *const libc::c_char,
)