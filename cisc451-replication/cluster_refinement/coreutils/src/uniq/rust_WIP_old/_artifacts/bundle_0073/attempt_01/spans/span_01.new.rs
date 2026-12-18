unsafe extern "C" fn mcel_scanz(p: *const libc::c_char) -> mcel_t {
    mcel_scant(p, 0)
}