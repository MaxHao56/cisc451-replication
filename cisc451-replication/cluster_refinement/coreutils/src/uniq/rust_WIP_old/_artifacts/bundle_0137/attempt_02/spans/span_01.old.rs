pub unsafe extern "C" fn mcel_scan(
    mut p: *const libc::c_char,
    mut lim: *const libc::c_char,
) -> mcel_t {
    let mut c: libc::c_char = *p;
    if mcel_isbasic(c) {
        return mcel_ch(c as char32_t, 1 as libc::c_int as size_t);
    }
    let mut mbs: mbstate_t = mbstate_t {
        __count: 0,
        __value: C2RustUnnamed { __wch: 0 },
    };
    mbs.__count = 0 as libc::c_int;
    let mut ch: char32_t = 0;
    let mut len: size_t = mbrtoc32(
        &mut ch,
        p,
        lim.offset_from(p) as libc::c_long as size_t,
        &mut mbs,
    );
    if ((-(1 as libc::c_int) as size_t).wrapping_div(2 as libc::c_int as libc::c_ulong)
        < len) as libc::c_int as libc::c_long != 0
    {
        return mcel_err(c as libc::c_uchar);
    }
    return mcel_ch(ch, len);
}