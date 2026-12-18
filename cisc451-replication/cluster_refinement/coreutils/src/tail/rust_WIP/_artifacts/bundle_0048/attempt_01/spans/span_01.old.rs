unsafe extern "C" fn ignore_fifo_and_pipe(
    mut f: *mut File_spec,
    mut n_files: size_t,
) -> size_t {
    let mut n_viable: size_t = 0 as libc::c_int as size_t;
    let mut i: size_t = 0 as libc::c_int as size_t;
    while i < n_files {
        let mut is_a_fifo_or_pipe: bool = strcmp(
            (*f.offset(i as isize)).name,
            b"-\0" as *const u8 as *const libc::c_char,
        ) == 0 as libc::c_int && !(*f.offset(i as isize)).ignore
            && 0 as libc::c_int <= (*f.offset(i as isize)).fd
            && ((*f.offset(i as isize)).mode & 0o170000 as libc::c_int as libc::c_uint
                == 0o10000 as libc::c_int as libc::c_uint
                || 1 as libc::c_int != 1 as libc::c_int
                    && isapipe((*f.offset(i as isize)).fd) != 0);
        if is_a_fifo_or_pipe {
            (*f.offset(i as isize)).fd = -(1 as libc::c_int);
            (*f.offset(i as isize)).ignore = 1 as libc::c_int != 0;
        } else {
            n_viable = n_viable.wrapping_add(1);
            n_viable;
        }
        i = i.wrapping_add(1);
        i;
    }
    return n_viable;
}