pub unsafe extern "C" fn get_stat_birthtime(mut _st: *const stat) -> timespec {
    let mut t: timespec = timespec { tv_sec: 0, tv_nsec: 0 };
    t = {
        let mut init = timespec {
            tv_sec: -(1 as libc::c_int) as __time_t,
            tv_nsec: -(1 as libc::c_int) as __syscall_slong_t,
        };
        init
    };
    return t;
}