unsafe extern "C" fn ignorable(err: libc::c_int) -> bool {
    !filter_command.is_null() && err == 32
}