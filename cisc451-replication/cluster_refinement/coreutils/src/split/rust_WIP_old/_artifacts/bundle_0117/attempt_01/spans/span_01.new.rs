unsafe extern "C" fn usable_st_size(sb: *const stat) -> bool {
    let sb = &*sb;
    sb.st_mode & 0o170000 == 0o100000
        || sb.st_mode & 0o170000 == 0o120000
        || sb.st_mode.wrapping_sub(sb.st_mode) != 0
        || 0 != 0
}