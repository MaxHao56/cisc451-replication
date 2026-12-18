unsafe extern "C" fn strtoint_die(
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
        if 1 != 0 {
            unreachable!();
        }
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
        if __errstatus != 0 {
            unreachable!();
        }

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
        if __errstatus != 0 {
            unreachable!();
        }
    };
}
unsafe extern "C" fn parse_n_units(
    arg: *const libc::c_char,
    multipliers: *const libc::c_char,
    msgid: *const libc::c_char,
)