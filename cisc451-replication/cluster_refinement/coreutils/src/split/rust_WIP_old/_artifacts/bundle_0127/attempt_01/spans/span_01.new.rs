pub unsafe extern "C" fn setlocale_null_unlocked(
    category: libc::c_int,
) -> *const libc::c_char {
    setlocale(category, std::ptr::null())
}
#