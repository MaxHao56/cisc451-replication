unsafe extern "C" fn record_or_unlink_tempfile(
    mut fn_0: *const libc::c_char,
    mut _fp: *mut FILE,
) {
    unlink(fn_0);
}