pub unsafe extern "C" fn mcel_scant(
    mut p: *const libc::c_char,
    mut terminator: libc::c_char,
) -> mcel_t {
    if mcel_isbasic(*p) {
        return mcel_ch(*p as char32_t, 1 as libc::c_int as size_t);
    }
    let mut lim: *const libc::c_char = p.offset(1 as libc::c_int as isize);
    let mut i: libc::c_int = 0 as libc::c_int;
    while i < MCEL_LEN_MAX as libc::c_int - 1 as libc::c_int {
        lim = lim
            .offset(
                (*lim as libc::c_int != terminator as libc::c_int) as libc::c_int
                    as isize,
            );
        i += 1;
        i;
    }
    return mcel_scan(p, lim);
}