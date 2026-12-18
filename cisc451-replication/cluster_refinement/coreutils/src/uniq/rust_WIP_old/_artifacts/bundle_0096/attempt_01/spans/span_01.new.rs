unsafe extern "C" fn mcel_isbasic(c: libc::c_char) -> bool {
    (0 <= c as i32 && (c as i32) < MCEL_ERR_MIN as i32)
}
#[inline]
u