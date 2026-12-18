unsafe extern "C" fn parse_n_units(
    mut arg: *const libc::c_char,
    mut multipliers: *const libc::c_char,
    mut msgid: *const libc::c_char,
) -> intmax_t {
    let mut n: intmax_t = 0;
    if (LONGINT_OVERFLOW as libc::c_int as libc::c_uint)
        < xstrtoimax(
            arg,
            0 as *mut *mut libc::c_char,
            10 as libc::c_int,
            &mut n,
            multipliers,
        ) as libc::c_uint || n < 1 as libc::c_int as libc::c_long
    {
        strtoint_die(msgid, arg);
    }
    return n;
}