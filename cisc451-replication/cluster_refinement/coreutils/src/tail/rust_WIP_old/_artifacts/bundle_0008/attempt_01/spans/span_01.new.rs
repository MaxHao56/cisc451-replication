pub unsafe extern "C" fn iopoll(
    fdin: libc::c_int,
    fdout: libc::c_int,
    block: bool,
) -> libc::c_int {
    iopoll_internal(fdin, fdout, block, true)
}