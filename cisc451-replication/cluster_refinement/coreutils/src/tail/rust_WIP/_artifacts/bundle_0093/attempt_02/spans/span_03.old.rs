pub unsafe extern "C" fn iopoll(
    mut fdin: libc::c_int,
    mut fdout: libc::c_int,
    mut block: bool,
) -> libc::c_int {
    return iopoll_internal(fdin, fdout, block, 1 as libc::c_int != 0);
}