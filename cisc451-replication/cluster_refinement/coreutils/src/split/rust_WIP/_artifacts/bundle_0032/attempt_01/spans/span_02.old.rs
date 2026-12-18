unsafe extern "C" fn ignorable(mut err: libc::c_int) -> bool {
    return !filter_command.is_null() && err == 32 as libc::c_int;
}