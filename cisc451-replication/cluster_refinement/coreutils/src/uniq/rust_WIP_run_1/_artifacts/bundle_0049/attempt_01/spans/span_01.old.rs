pub unsafe extern "C" fn emit_bug_reporting_address() {
    fputs_unlocked(b"\n\0" as *const u8 as *const libc::c_char, stdout);
    printf(
        gettext(b"Report bugs to: %s\n\0" as *const u8 as *const libc::c_char),
        b"bug-coreutils@gnu.org\0" as *const u8 as *const libc::c_char,
    );
    printf(
        gettext(b"%s home page: <%s>\n\0" as *const u8 as *const libc::c_char),
        b"GNU coreutils\0" as *const u8 as *const libc::c_char,
        b"https://www.gnu.org/software/coreutils/\0" as *const u8 as *const libc::c_char,
    );
    printf(
        gettext(
            b"General help using GNU software: <%s>\n\0" as *const u8
                as *const libc::c_char,
        ),
        b"https://www.gnu.org/gethelp/\0" as *const u8 as *const libc::c_char,
    );
}