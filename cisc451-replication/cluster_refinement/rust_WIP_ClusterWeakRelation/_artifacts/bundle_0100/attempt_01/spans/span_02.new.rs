unsafe extern "C" fn emit_stdin_note() {
    fputs_unlocked(
        gettext(
            b"\nWith no FILE, or when FILE is -, read standard input.\n\0".as_ptr()
                as *const libc::c_char,
        ),
        stdout,
    );
}