unsafe extern "C" fn any_non_remote_file(
    mut f: *const File_spec,
    mut n_files: size_t,
) -> bool {
    let mut i: size_t = 0 as libc::c_int as size_t;
    while i < n_files {
        if 0 as libc::c_int <= (*f.offset(i as isize)).fd
            && !(*f.offset(i as isize)).remote
        {
            return 1 as libc::c_int != 0;
        }
        i = i.wrapping_add(1);
        i;
    }
    return 0 as libc::c_int != 0;
}