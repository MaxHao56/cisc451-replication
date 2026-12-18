pub unsafe extern "C" fn set_quoting_flags(
    mut o: *mut quoting_options,
    mut i: libc::c_int,
) -> libc::c_int {
    let mut r: libc::c_int = 0;
    if o.is_null() {
        o = &mut default_quoting_options;
    }
    r = (*o).flags;
    (*o).flags = i;
    return r;
}