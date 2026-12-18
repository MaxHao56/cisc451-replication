pub unsafe extern "C" fn argmatch_invalid(
    mut context: *const libc::c_char,
    mut value: *const libc::c_char,
    mut problem: ptrdiff_t,
) {
    let mut format: *const libc::c_char = if problem
        == -(1 as libc::c_int) as libc::c_long
    {
        gettext(b"invalid argument %s for %s\0" as *const u8 as *const libc::c_char)
    } else {
        gettext(b"ambiguous argument %s for %s\0" as *const u8 as *const libc::c_char)
    };
    if 0 != 0 {
        error(
            0 as libc::c_int,
            0 as libc::c_int,
            format,
            quotearg_n_style(0 as libc::c_int, locale_quoting_style, value),
            quote_n(1 as libc::c_int, context),
        );
        if 0 as libc::c_int != 0 as libc::c_int {
            unreachable!();
        } else {};
    } else {
        ({
            let __errstatus: libc::c_int = 0 as libc::c_int;
            error(
                __errstatus,
                0 as libc::c_int,
                format,
                quotearg_n_style(0 as libc::c_int, locale_quoting_style, value),
                quote_n(1 as libc::c_int, context),
            );
            if __errstatus != 0 as libc::c_int {
                unreachable!();
            } else {};
            
        });
        ({
            let __errstatus: libc::c_int = 0 as libc::c_int;
            error(
                __errstatus,
                0 as libc::c_int,
                format,
                quotearg_n_style(0 as libc::c_int, locale_quoting_style, value),
                quote_n(1 as libc::c_int, context),
            );
            if __errstatus != 0 as libc::c_int {
                unreachable!();
            } else {};
            
        });
    };
}