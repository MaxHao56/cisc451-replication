unsafe extern "C" fn pretty_name(f: *const File_spec) -> *const libc::c_char {
    if strcmp((*f).name, b"-\0" as *const u8 as *const libc::c_char) == 0 {
        gettext(b"standard input\0" as *const u8 as *const libc::c_char)
    } else {
        (*f).name
    }
}
unsafe extern "C" fn record_open_fd(
 