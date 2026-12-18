pub fn rpl_fflush(mut stream: *mut FILE) -> libc::c_int {
    if stream.is_null() || unsafe { __freading(stream) == 0 } {
        return unsafe { fflush(stream) };
    }
    unsafe { clear_ungetc_buffer_preserving_position(stream) };
    unsafe { return fflush(stream) };
}