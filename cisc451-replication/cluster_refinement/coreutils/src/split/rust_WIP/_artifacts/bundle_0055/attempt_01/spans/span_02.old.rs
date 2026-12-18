pub unsafe extern "C" fn setlocale_null(
    mut category: libc::c_int,
) -> *const libc::c_char {
    return setlocale_null_unlocked(category);
}