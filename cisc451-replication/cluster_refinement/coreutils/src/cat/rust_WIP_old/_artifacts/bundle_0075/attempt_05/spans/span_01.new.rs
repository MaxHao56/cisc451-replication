pub fn emit_bug_reporting_address() {
    let bug_report_address = "bug-coreutils@gnu.org\0";
    let coreutils_homepage = "https://www.gnu.org/software/coreutils/\0";
    let general_help_page = "https://www.gnu.org/gethelp/\0";
    let gnu_coreutils = "GNU coreutils\0";

    unsafe {
        let stdout_ptr = libc::stdout as *mut libc::FILE;
        fputs_unlocked(b"\n\0".as_ptr() as *const libc::c_char, stdout_ptr);
        let fmt_str = gettext(b"Report bugs to: %s\n\0".as_ptr() as *const libc::c_char);
        printf(fmt_str, bug_report_address.as_ptr() as *const libc::c_char);

        let fmt_str = gettext(b"%s home page: <%s>\n\0".as_ptr() as *const libc::c_char);
        printf(fmt_str, gnu_coreutils.as_ptr() as *const libc::c_char, coreutils_homepage.as_ptr() as *const libc::c_char);

        let fmt_str = gettext(b"General help using GNU software: <%s>\n\0".as_ptr() as *const libc::c_char);
        printf(fmt_str, general_help_page.as_ptr() as *const libc::c_char);
    }
}