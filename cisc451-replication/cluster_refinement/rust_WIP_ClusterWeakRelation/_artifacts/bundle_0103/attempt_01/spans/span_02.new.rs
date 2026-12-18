    mut msgid: *const libc::c_char,
    mut arg: *const libc::c_char,
) {
    if false {
        error(
            1,
            if *__errno_location() == 22 {
                0
            } else {
                *__errno_location()
            },
            b"%s: %s\0" as *const u8 as *const libc::c_char,
            gettext(msgid),
            quote(arg),
        );
        unreachable!();
    } else {
        let __errstatus: libc::c_int = 1;
        error(
            __errstatus,
            if *__errno_location() == 22 {
                0
            } else {
                *__errno_location()
            },
            b"%s: %s\0" as *const u8 as *const libc::c_char,
            gettext(msgid),
            quote(arg),
        );
        unreachable!();

        let __errstatus: libc::c_int = 1;
        error(
            __errstatus,
            if *__errno_location() == 22 {
                0
            } else {
                *__errno_location()
            },
            b"%s: %s\0" as *const u8 as *const libc::c_char,
            gettext(msgid),
            quote(arg),
        );
        unreachable!();
    };
}
unsafe extern "C" fn parse_n_units(
    arg: *const libc::c_char,
    multipliers: *const libc::c_char,
    msgid: *const libc::c_char,
) -> intmax_t {
    let mut n: intmax_t = 0;
    if (LONGINT_OVERFLOW as libc::c_int as libc::c_uint)
        < xstrtoimax(
            arg,
            std::ptr::null_mut(),
            10,
 