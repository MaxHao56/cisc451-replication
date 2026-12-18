pub unsafe extern "C" fn setlocale_null_unlocked(
    mut category: libc::c_int,
) -> *const libc::c_char {
    let result: *const libc::c_char = setlocale(category, 0 as *const libc::c_char);
    result
}