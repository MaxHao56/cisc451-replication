unsafe extern "C" fn strtoint_die(
    mut msgid: *const libc::c_char,
    mut arg: *const libc::c_char,
) {
    if 0 != 0 {
        error(
            1 as libc::c_int,
            if *__errno_location() == 22 as libc::c_int {
                0 as libc::c_int
            } else {
                *__errno_location()
            },
            b"%s: %s\0" as *const u8 as *const libc::c_char,
            gettext(msgid),
            quote(arg),
        );
        if 1 as libc::c_int != 0 as libc::c_int {
            unreachable!();
        } else {};
    } else {
        ({
            let __errstatus: libc::c_int = 1 as libc::c_int;
            error(
                __errstatus,
                if *__errno_location() == 22 as libc::c_int {
                    0 as libc::c_int
                } else {
                    *__errno_location()
                },
                b"%s: %s\0" as *const u8 as *const libc::c_char,
                gettext(msgid),
                quote(arg),
            );
            if __errstatus != 0 as libc::c_int {
                unreachable!();
            } else {};
            
        });
        ({
            let __errstatus: libc::c_int = 1 as libc::c_int;
            error(
                __errstatus,
                if *__errno_location() == 22 as libc::c_int {
                    0 as libc::c_int
                } else {
                    *__errno_location()
                },
                b"%s: %s\0" as *const u8 as *const libc::c_char,
                gettext(msgid),
                quote(arg),
            );
            if __errstatus != 0 as libc::c_int {
                unreachable!();
            } else {};
            
        });
    };
}