pub unsafe extern "C" fn clone_quoting_options(
    o: *mut quoting_options,
) -> *mut quoting_options {
    let e: libc::c_int = *__errno_location();
    let p: *mut quoting_options = xmemdup(
        (if !o.is_null() {
            o
        } else {
            &mut default_quoting_options as *mut quoting_options
        }) as *const libc::c_void,
        std::mem::size_of::<quoting_options>() as libc::c_ulong,
    ) as *mut quoting_options;
    *__errno_location() = e;
    p
}