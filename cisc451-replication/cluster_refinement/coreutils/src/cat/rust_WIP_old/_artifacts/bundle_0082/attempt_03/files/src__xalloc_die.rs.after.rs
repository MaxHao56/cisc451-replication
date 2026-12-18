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
pub fn xalloc_die() -> ! {
    let errstatus = exit_failure;
    error(
        errstatus,
        0,
        "%s",
        gettext("memory exhausted"),
    );
    if errstatus != 0 {
        unreachable!();
    }

    abort();
}
