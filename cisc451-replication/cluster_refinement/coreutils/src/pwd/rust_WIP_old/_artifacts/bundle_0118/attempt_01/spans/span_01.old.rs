pub unsafe extern "C" fn usage(mut status: libc::c_int) {
    if status != 0 as libc::c_int {
        fprintf(
            stderr,
            gettext(
                b"Try '%s --help' for more information.\n\0" as *const u8
                    as *const libc::c_char,
            ),
            program_name,
        );
    } else {
        printf(
            gettext(b"Usage: %s [OPTION]...\n\0" as *const u8 as *const libc::c_char),
            program_name,
        );
        fputs_unlocked(
            gettext(
                b"Print the full filename of the current working directory.\n\n\0"
                    as *const u8 as *const libc::c_char,
            ),
            stdout,
        );
        fputs_unlocked(
            gettext(
                b"  -L, --logical   use PWD from environment, even if it contains symlinks\n\0"
                    as *const u8 as *const libc::c_char,
            ),
            stdout,
        );
        fputs_unlocked(
            gettext(
                b"  -P, --physical  resolve all symlinks\n\0" as *const u8
                    as *const libc::c_char,
            ),
            stdout,
        );
        fputs_unlocked(
            gettext(
                b"      --help        display this help and exit\n\0" as *const u8
                    as *const libc::c_char,
            ),
            stdout,
        );
        fputs_unlocked(
            gettext(
                b"      --version     output version information and exit\n\0"
                    as *const u8 as *const libc::c_char,
            ),
            stdout,
        );
        fputs_unlocked(
            gettext(
                b"\nIf no option is specified, -P is assumed.\n\0" as *const u8
                    as *const libc::c_char,
            ),
            stdout,
        );
        printf(
            gettext(
                b"\nYour shell may have its own version of %s, which usually supersedes\nthe version described here.  Please refer to your shell's documentation\nfor details about the options it supports.\n\0"
                    as *const u8 as *const libc::c_char,
            ),
            b"pwd\0" as *const u8 as *const libc::c_char,
        );
        emit_ancillary_info(b"pwd\0" as *const u8 as *const libc::c_char);
    }
    exit(status);
}