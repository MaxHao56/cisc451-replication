unsafe extern "C" fn record_or_unlink_tempfile(
    fn_0: *const libc::c_char,
    _fp: *mut FILE,
) {
    unlink(fn_0);
}