unsafe extern "C" fn check_output_alive() {
    if !monitor_output {
        return;
    }
    if iopoll(-(1 as libc::c_int), 1 as libc::c_int, 0 as libc::c_int != 0)
        == -(2 as libc::c_int)
    {
        die_pipe();
    }
}