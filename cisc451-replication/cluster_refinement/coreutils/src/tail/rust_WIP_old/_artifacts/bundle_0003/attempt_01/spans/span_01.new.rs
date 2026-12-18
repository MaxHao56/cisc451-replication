pub unsafe extern "C" fn set_quoting_flags(
    mut o: *mut quoting_options,
    mut i: libc::c_int,
) -> libc::c_int {
    let mut r: libc::c_int = 0;
    let mut o = if o.is_null() {
        &mut default_quoting_options
    } else {
        o
    };
    r = (*o).flags;
 