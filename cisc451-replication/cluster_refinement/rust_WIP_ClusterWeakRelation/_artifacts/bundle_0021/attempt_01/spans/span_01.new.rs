pub unsafe extern "C" fn clone_quoting_options(
    o: *mut quoting_options,
) -> *mut quoting_options {
    let mut e: libc::c_int = *__errno_location();
    let o_ptr = if o.is_null() {
        &mut default_quoting_options as *mut quoting_options
    } else {
        o
    };
    let p: *mut quoting_options = xmemdup(
        o_ptr as *const libc::c_void,
        ::core::mem::size_of::<quoting_options>() as libc::c_ulong,
    ) as *mut quoting_options;
    *__errno_location() = e;
 