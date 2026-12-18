pub unsafe extern "C" fn _gl_alloc_nomem() -> *mut libc::c_void {
    *__errno_location() = libc::ENOMEM as libc::c_int;
    std::ptr::null_mut()
}