pub unsafe extern "C" fn setlocale_null(
    category: libc::c_int,
) -> *const libc::c_char {
    setlocale_null_unlocked(category)
}