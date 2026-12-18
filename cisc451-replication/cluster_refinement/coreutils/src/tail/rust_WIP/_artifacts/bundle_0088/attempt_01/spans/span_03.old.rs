pub unsafe extern "C" fn mdir_name(mut file: *const libc::c_char) -> *mut libc::c_char {
    let mut length: size_t = dir_len(file);
    let mut append_dot: bool = length == 0 as libc::c_int as libc::c_ulong
        || 0 as libc::c_int != 0 && length == 0 as libc::c_int as libc::c_ulong
            && *file.offset(2 as libc::c_int as isize) as libc::c_int != '\0' as i32
            && !(*file.offset(2 as libc::c_int as isize) as libc::c_int == '/' as i32);
    let mut dir: *mut libc::c_char = malloc(
        length
            .wrapping_add(append_dot as libc::c_ulong)
            .wrapping_add(1 as libc::c_int as libc::c_ulong),
    ) as *mut libc::c_char;
    if dir.is_null() {
        return 0 as *mut libc::c_char;
    }
    memcpy(dir as *mut libc::c_void, file as *const libc::c_void, length);
    if append_dot {
        let fresh0 = length;
        length = length.wrapping_add(1);
        *dir.offset(fresh0 as isize) = '.' as i32 as libc::c_char;
    }
    *dir.offset(length as isize) = '\0' as i32 as libc::c_char;
    return dir;
}