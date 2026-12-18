pub unsafe extern "C" fn base_len(mut name: *const libc::c_char) -> size_t {
    let mut len: size_t = 0;
    let mut prefix_len: size_t = 0 as libc::c_int as size_t;
    len = strlen(name);
    while (1 as libc::c_int as libc::c_ulong) < len
        && *name.offset(len.wrapping_sub(1 as libc::c_int as libc::c_ulong) as isize)
            as libc::c_int == '/' as i32
    {
        len = len.wrapping_sub(1);
        len;
    }
    if 0 as libc::c_int != 0 && len == 1 as libc::c_int as libc::c_ulong
        && *name.offset(0 as libc::c_int as isize) as libc::c_int == '/' as i32
        && *name.offset(1 as libc::c_int as isize) as libc::c_int == '/' as i32
        && *name.offset(2 as libc::c_int as isize) == 0
    {
        return 2 as libc::c_int as size_t;
    }
    if 0 as libc::c_int != 0 && prefix_len != 0 && len == prefix_len
        && *name.offset(prefix_len as isize) as libc::c_int == '/' as i32
    {
        return prefix_len.wrapping_add(1 as libc::c_int as libc::c_ulong);
    }
    return len;
}