pub fn clone_quoting_options(o: *mut quoting_options) -> *mut quoting_options {
    let mut e: libc::c_int = unsafe { *__errno_location() };
    let p: *mut quoting_options = unsafe {
        xmemdup(
            (if !o.is_null() {
                o
            } else {
                &mut default_quoting_options as *mut quoting_options
            }) as *const libc::c_void,
            ::core::mem::size_of::<quoting_options>() as libc::c_ulong,
        ) as *mut quoting_options
    };
    unsafe { *__errno_location() = e };
    p
}