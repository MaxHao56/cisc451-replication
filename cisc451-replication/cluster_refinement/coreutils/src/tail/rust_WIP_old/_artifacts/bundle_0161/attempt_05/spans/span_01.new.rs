unsafe extern "C" fn any_live_files(
    f: *const File_spec,
    n_files: size_t,
) -> bool {
    if reopen_inaccessible_files != 0
        && follow_mode as libc::c_uint == Follow_name as libc::c_int as libc::c_uint
    {
        return true;
    }
    let mut i: size_t = 0;
    while i < n_files {
        if 0 <= (*f.offset(i as isize)).fd {
            return true;
        } else if !(*f.offset(i as isize)).ignore
            && reopen_inaccessible_files != 0
        {
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}
u