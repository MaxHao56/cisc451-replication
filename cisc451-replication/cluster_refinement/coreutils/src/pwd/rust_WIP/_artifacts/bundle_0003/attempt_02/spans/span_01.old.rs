pub unsafe extern "C" fn set_char_quoting(
    mut o: *mut quoting_options,
    mut c: libc::c_char,
    mut i: libc::c_int,
) -> libc::c_int {
    let mut uc: libc::c_uchar = c as libc::c_uchar;
    let mut p: *mut libc::c_uint = ((*(if !o.is_null() {
        o
    } else {
        &mut default_quoting_options as *mut quoting_options
    }))
        .quote_these_too)
        .as_mut_ptr()
        .offset(
            (uc as libc::c_ulong)
                .wrapping_div(
                    (::core::mem::size_of::<libc::c_int>() as libc::c_ulong)
                        .wrapping_mul(8 as libc::c_int as libc::c_ulong),
                ) as isize,
        );
    let mut shift: libc::c_int = (uc as libc::c_ulong)
        .wrapping_rem(
            (::core::mem::size_of::<libc::c_int>() as libc::c_ulong)
                .wrapping_mul(8 as libc::c_int as libc::c_ulong),
        ) as libc::c_int;
    let mut r: libc::c_int = (*p >> shift & 1 as libc::c_int as libc::c_uint)
        as libc::c_int;
    *p ^= ((i & 1 as libc::c_int ^ r) << shift) as libc::c_uint;
    return r;
}