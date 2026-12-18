unsafe extern "C" fn usable_st_size(sb: *const stat) -> bool {
    let mode = (*sb).st_mode;
    mode & 0o170000 as libc::c_uint == 0o100000 as libc::c_uint
        || mode & 0o170000 as libc::c_uint == 0o120000 as libc::c_uint
        || mode.wrapping_sub(mode) != 0
        || false
}