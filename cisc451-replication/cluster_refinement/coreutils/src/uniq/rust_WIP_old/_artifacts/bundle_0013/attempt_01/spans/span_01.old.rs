pub unsafe extern "C" fn freebuffer(mut linebuffer: *mut linebuffer) {
    free((*linebuffer).buffer as *mut libc::c_void);
}