pub unsafe extern "C" fn freebuffer(mut linebuffer: *mut linebuffer) {
    libc::free((*linebuffer).buffer as *mut libc::c_void);
}