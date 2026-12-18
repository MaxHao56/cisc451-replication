use ::libc;
extern "C" {
    fn abort() -> !;
    fn error(
        __status: libc::c_int,
        __errnum: libc::c_int,
        __format: *const libc::c_char,
        _: ...
    );
    static mut exit_failure: libc::c_int;
    fn gettext(__msgid: *const libc::c_char) -> *mut libc::c_char;
}
#[no_mangle]
fn xalloc_die() -> ! {
    unsafe {
        if false {
            error(
                exit_failure,
                0,
                b"%s\0" as *const u8 as *const libc::c_char,
                gettext(b"memory exhausted\0" as *const u8 as *const libc::c_char),
            );
            if exit_failure != 0 {
                unreachable!();
            }
        } else {
            let __errstatus: i32 = exit_failure;
            error(
                __errstatus,
                0,
                b"%s\0" as *const u8 as *const libc::c_char,
                gettext(b"memory exhausted\0" as *const u8 as *const libc::c_char),
            );
            if __errstatus != 0 {
                unreachable!();
            }

            let __errstatus: i32 = exit_failure;
            error(
                __errstatus,
                0,
                b"%s\0" as *const u8 as *const libc::c_char,
                gettext(b"memory exhausted\0" as *const u8 as *const libc::c_char),
            );
            if __errstatus != 0 {
                unreachable!();
            }
        };
        abort();
    }
}
