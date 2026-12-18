pub unsafe extern "C" fn _gl_alloc_nomem() -> *mut libc::c_void {
    *__errno_location() = libc::ENOMEM;
    std::ptr::null_mut()
}