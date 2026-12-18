pub unsafe extern "C" fn mcel_scanz(mut p: *const libc::c_char) -> mcel_t {
    return mcel_scant(p, '\0' as i32 as libc::c_char);
}