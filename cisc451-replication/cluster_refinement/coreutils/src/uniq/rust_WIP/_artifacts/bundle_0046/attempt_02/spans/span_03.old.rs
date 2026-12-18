unsafe extern "C" fn size_opt(
    mut opt: *const libc::c_char,
    mut msgid: *const libc::c_char,
) -> idx_t {
    let mut size: intmax_t = 0;
    if (LONGINT_OVERFLOW as libc::c_int as libc::c_uint)
        < xstrtoimax(
            opt,
            0 as *mut *mut libc::c_char,
            10 as libc::c_int,
            &mut size,
            b"\0" as *const u8 as *const libc::c_char,
        ) as libc::c_uint || size < 0 as libc::c_int as libc::c_long
    {
        if 0 != 0 {
            error(
                1 as libc::c_int,
                0 as libc::c_int,
                b"%s: %s\0" as *const u8 as *const libc::c_char,
                opt,
                gettext(msgid),
            );
            if 1 as libc::c_int != 0 as libc::c_int {
                unreachable!();
            } else {};
        } else {
            ({
                let __errstatus: libc::c_int = 1 as libc::c_int;
                error(
                    __errstatus,
                    0 as libc::c_int,
                    b"%s: %s\0" as *const u8 as *const libc::c_char,
                    opt,
                    gettext(msgid),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
            ({
                let __errstatus: libc::c_int = 1 as libc::c_int;
                error(
                    __errstatus,
                    0 as libc::c_int,
                    b"%s: %s\0" as *const u8 as *const libc::c_char,
                    opt,
                    gettext(msgid),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
        };
    }
    return if size < 9223372036854775807 as libc::c_long {
        size
    } else {
        9223372036854775807 as libc::c_long
    };
}