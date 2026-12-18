pub unsafe extern "C" fn rpl_fflush(mut stream: *mut FILE) -> libc::c_int {
    if stream.is_null() || !(__freading(stream) != 0 as libc::c_int) {
        return fflush(stream);
    }
    clear_ungetc_buffer_preserving_position(stream);
    return fflush(stream);
}