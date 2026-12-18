unsafe extern "C" fn any_live_files(
    mut f: *const File_spec,
    mut n_files: size_t,
) -> bool {
    if reopen_inaccessible_files as libc::c_int != 0
        && follow_mode as libc::c_uint == Follow_name as libc::c_int as libc::c_uint
    {
        return 1 as libc::c_int != 0;
    }
    let mut i: size_t = 0 as libc::c_int as size_t;
    while i < n_files {
        if 0 as libc::c_int <= (*f.offset(i as isize)).fd {
            return 1 as libc::c_int != 0
        } else if !(*f.offset(i as isize)).ignore
            && reopen_inaccessible_files as libc::c_int != 0
        {
            return 1 as libc::c_int != 0
        }
        i = i.wrapping_add(1);
        i;
    }
    return 0 as libc::c_int != 0;
}