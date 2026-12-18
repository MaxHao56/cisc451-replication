unsafe extern "C" fn tailable_stdin(
    mut f: *const File_spec,
    mut n_files: size_t,
) -> bool {
    let mut i: size_t = 0 as libc::c_int as size_t;
    while i < n_files {
        if !(*f.offset(i as isize)).ignore
            && strcmp(
                (*f.offset(i as isize)).name,
                b"-\0" as *const u8 as *const libc::c_char,
            ) == 0 as libc::c_int
        {
            return 1 as libc::c_int != 0;
        }
        i = i.wrapping_add(1);
        i;
    }
    return 0 as libc::c_int != 0;
}