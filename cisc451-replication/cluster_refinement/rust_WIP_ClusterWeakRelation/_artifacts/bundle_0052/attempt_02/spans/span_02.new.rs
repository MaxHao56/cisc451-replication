pub unsafe extern "C" fn hard_locale(category: libc::c_int) -> bool {
    let mut locale: [libc::c_char; 257] = [0; 257];
    if setlocale_null_r(
        category,
        locale.as_mut_ptr(),
        core::mem::size_of::<[libc::c_char; 257]>() as libc::c_ulong,
    ) != 0
    {
        return false;
    }

    if strcmp(locale.as_mut_ptr(), b"C\0" as *const u8 as *const libc::c_char) == 0
        || strcmp(locale.as_mut_ptr(), b"POSIX\0" as *const u8 as *const libc::c_char) == 0
    {
        return false;
    }

    true
}