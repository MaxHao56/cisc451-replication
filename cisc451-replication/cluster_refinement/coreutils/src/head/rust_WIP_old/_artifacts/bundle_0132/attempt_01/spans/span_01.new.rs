unsafe extern "C" fn write_header(filename: *const libc::c_char) {
    static mut FIRST_FILE: bool = true;
    printf(
        b"%s==> %s <==\n\0" as *const u8 as *const libc::c_char,
        if FIRST_FILE {
            b"\0" as *const u8 as *const libc::c_char
        } else {
            b"\n\0" as *const u8 as *const libc::c_char
        },
        filename,
    );
    FIRST_FILE = false;
}