pub unsafe extern "C" fn dir_len(mut file: *const libc::c_char) -> size_t {
    let mut prefix_length: size_t = 0 as libc::c_int as size_t;
    let mut length: size_t = 0;
    prefix_length = (prefix_length as libc::c_ulong)
        .wrapping_add(
            (if prefix_length != 0 as libc::c_int as libc::c_ulong {
                (0 as libc::c_int != 0
                    && *file.offset(prefix_length as isize) as libc::c_int == '/' as i32)
                    as libc::c_int
            } else if *file.offset(0 as libc::c_int as isize) as libc::c_int
                == '/' as i32
            {
                if 0 as libc::c_int != 0
                    && *file.offset(1 as libc::c_int as isize) as libc::c_int
                        == '/' as i32
                    && !(*file.offset(2 as libc::c_int as isize) as libc::c_int
                        == '/' as i32)
                {
                    2 as libc::c_int
                } else {
                    1 as libc::c_int
                }
            } else {
                0 as libc::c_int
            }) as libc::c_ulong,
        ) as size_t as size_t;
    length = (last_component(file)).offset_from(file) as libc::c_long as size_t;
    while prefix_length < length {
        if !(*file
            .offset(length.wrapping_sub(1 as libc::c_int as libc::c_ulong) as isize)
            as libc::c_int == '/' as i32)
        {
            break;
        }
        length = length.wrapping_sub(1);
        length;
    }
    return length;
}