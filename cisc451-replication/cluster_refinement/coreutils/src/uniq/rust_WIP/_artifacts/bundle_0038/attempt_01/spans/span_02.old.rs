pub unsafe extern "C" fn xalloc_die() {
    if 0 != 0 {
        error(
            exit_failure,
            0 as libc::c_int,
            b"%s\0" as *const u8 as *const libc::c_char,
            gettext(b"memory exhausted\0" as *const u8 as *const libc::c_char),
        );
        if exit_failure != 0 as libc::c_int {
            unreachable!();
        } else {};
    } else {
        ({
            let __errstatus: libc::c_int = exit_failure;
            error(
                __errstatus,
                0 as libc::c_int,
                b"%s\0" as *const u8 as *const libc::c_char,
                gettext(b"memory exhausted\0" as *const u8 as *const libc::c_char),
            );
            if __errstatus != 0 as libc::c_int {
                unreachable!();
            } else {};
            
        });
        ({
            let __errstatus: libc::c_int = exit_failure;
            error(
                __errstatus,
                0 as libc::c_int,
                b"%s\0" as *const u8 as *const libc::c_char,
                gettext(b"memory exhausted\0" as *const u8 as *const libc::c_char),
            );
            if __errstatus != 0 as libc::c_int {
                unreachable!();
            } else {};
            
        });
    };
    abort();
}