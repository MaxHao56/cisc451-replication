unsafe extern "C" fn pretty_name(mut f: *const File_spec) -> *const libc::c_char {
    return if strcmp((*f).name, b"-\0" as *const u8 as *const libc::c_char)
        == 0 as libc::c_int
    {
        gettext(b"standard input\0" as *const u8 as *const libc::c_char)
    } else {
        (*f).name
    };
}