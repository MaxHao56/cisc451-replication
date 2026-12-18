pub unsafe extern "C" fn iopoll_output_ok(fdout: libc::c_int) -> bool {
    (isapipe(fdout) > 0)
}