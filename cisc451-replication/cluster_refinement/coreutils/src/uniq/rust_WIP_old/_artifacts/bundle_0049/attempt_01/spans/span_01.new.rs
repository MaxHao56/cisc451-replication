pub unsafe extern "C" fn readlinebuffer(
    mut linebuffer: *mut linebuffer,
    mut stream: *mut FILE,
) -> *mut linebuffer {
    readlinebuffer_delim(linebuffer, stream, '\n' as i32 as libc::c_char)
}