unsafe extern "C" fn write_header(pretty_filename: *const libc::c_char) {
    static mut FIRST_FILE: bool = true;
    printf(
        b"%s==> %s <==\n\0" as *const u8 as *const libc::c_char,
        if FIRST_FILE {
            b"\0" as *const u8 as *const libc::c_char
        } else {
            b"\n\0" as *const u8 as *const libc::c_char
        },
        pretty_filename,
    );
    FIRST_FILE = false;
}