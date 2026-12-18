unsafe extern "C" fn file_name_free(mut p: *mut file_name) {
    free((*p).buf as *mut libc::c_void);
    free(p as *mut libc::c_void);
}