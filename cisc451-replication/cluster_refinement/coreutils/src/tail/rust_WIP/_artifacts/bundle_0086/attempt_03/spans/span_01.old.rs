unsafe extern "C" fn raw_comparator(
    mut a: *const libc::c_void,
    mut b: *const libc::c_void,
) -> bool {
    return a == b;
}