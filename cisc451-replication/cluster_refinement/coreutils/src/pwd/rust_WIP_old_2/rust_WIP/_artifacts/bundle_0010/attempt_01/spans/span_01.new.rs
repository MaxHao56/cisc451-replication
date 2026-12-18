pub fn xgetcwd() -> *mut libc::c_char {
    let cwd = unsafe {
        libc::getcwd(
            std::ptr::null_mut(),
            0,
        )
    };
    if cwd.is_null() {
        if unsafe { *libc::__errno_location() } == libc::ENOMEM as libc::c_int {
 