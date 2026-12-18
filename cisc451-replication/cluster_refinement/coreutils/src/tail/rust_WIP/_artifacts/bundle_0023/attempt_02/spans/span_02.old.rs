pub unsafe extern "C" fn iopoll_output_ok(mut fdout: libc::c_int) -> bool {
    return isapipe(fdout) > 0 as libc::c_int;
}