pub unsafe extern "C" fn argmatch_invalid(
    mut context: *const libc::c_char,
    mut value: *const libc::c_char,
    mut problem: ptrdiff_t,
) {
    let format: *const libc::c_char = if problem == -(1 as libc::c_int) as libc::c_long {
        gettext(b"invalid argument %s for %s\0" as *const u8 as *const libc::c_char)
    } else {
        gettext(b"ambiguous argument %s for %s\0" as *const u8 as *const libc::c_char)
    };

    if 0 != 0 {
        error(
            0,
            0,
            format,
            quotearg_n_style(0, locale_quoting_style, value),
            quote_n(1, context),
        );
        if 0 != 0 {
            unreachable!();
        }
    } else {
        let __errstatus: libc::c_int = 0;
        error(
            __errstatus,
            0,
            format,
            quotearg_n_style(0, locale_quoting_style, value),
            quote_n(1, context),
        );
        if __errstatus != 0 {
            unreachable!();
        }

        let __errstatus: libc::c_int = 0;
        error(
            __errstatus,
            0,
            format,
            quotearg_n_style(0, locale_quoting_style, value),
            quote_n(1, context),
        );
        if __errstatus != 0 {
            unreachable!();
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn argmatch_valid(
    mut arglist: *const *const libc::c_char,
    mut vallist: *const libc::c_void,
    mut valsize: size_t,
)