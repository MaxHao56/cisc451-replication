pub fn xstrdup(string: *const libc::c_char) -> *mut libc::c_char {
    let len = unsafe { strlen(string) };
    unsafe {
        xmemdup(
            string as *const libc::c_void,
 