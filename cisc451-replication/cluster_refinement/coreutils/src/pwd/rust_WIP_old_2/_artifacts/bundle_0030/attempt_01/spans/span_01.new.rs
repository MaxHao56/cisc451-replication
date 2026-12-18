pub fn xgetcwd() -> *mut libc::c_char {
    let cwd = unsafe {
        libc::getcwd(
            std::ptr::null_mut(),
            0,
        )
    };
    if cwd.is_null() {
        unsafe {
 