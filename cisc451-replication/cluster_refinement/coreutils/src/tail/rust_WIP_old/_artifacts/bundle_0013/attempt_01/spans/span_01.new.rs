pub unsafe extern "C" fn rpl_fcntl(
    mut fd: libc::c_int,
    mut action: libc::c_int,
    mut args: ...
) -> libc::c_int {
    let mut arg: ::core::ffi::VaListImpl;
    let mut result: libc::c_int = -(1 as libc::c_int);
    arg = args.clone();
    match action {
        0 => {
            let mut target: libc::c_int = arg.arg::<libc::c_int>();
            result = rpl_fcntl_DUPFD(fd, target);
        }
        1030 => {
            let mut target_0: libc::c_int = arg.arg::<libc::c_int>();
            result = rpl_fcntl_DUPFD_CLOEXEC(fd, target_0);
        }
        _ => {
            match action {
                1 | 3 | 1025 | 9 | 1032 | 1034 | 11 | 1033 | 0 | 1030 | 1026 | 2 | 4 | 8 | 1031 | 1024 | 10 => {
                    match action {
                        1 | 3 => {
                            let x: libc::c_int = arg.arg::<libc::c_int>();
                            result = fcntl(fd, action, x);
                        }
                        1025 => {
                            let x: libc::c_int = arg.arg::<libc::c_int>();
                            result = fcntl(fd, action, x);
                        }
                        9 => {
                            let x: libc::c_int = arg.arg::<libc::c_int>();
                            result = fcntl(fd, action, x);
                        }
                        1032 => {
                            let x: libc::c_int = arg.arg::<libc::c_int>();
                            result = fcntl(fd, action, x);
                        }
                        1034 => {
                            let x: libc::c_int = arg.arg::<libc::c_int>();
                            result = fcntl(fd, action, x);
                        }
                        11 => {
                            result = fcntl(fd, action);
                        }
                        1033 => {
                            let x: libc::c_int = arg.arg::<libc::c_int>();
                            result = fcntl(fd, action, x);
                        }
                        0 => {
                            let x: libc::c_int = arg.arg::<libc::c_int>();
                            result = fcntl(fd, action, x);
                        }
                        1030 => {
                            let x: libc::c_int = arg.arg::<libc::c_int>();
                            result = fcntl(fd, action, x);
                        }
                        1026 => {
                            let x: libc::c_int = arg.arg::<libc::c_int>();
                            result = fcntl(fd, action, x);
                        }
                        2 => {
                            let x: libc::c_int = arg.arg::<libc::c_int>();
                            result = fcntl(fd, action, x);
                        }
                        4 => {
                            let x: libc::c_int = arg.arg::<libc::c_int>();
                            result = fcntl(fd, action, x);
                        }
                        8 => {
                            let x: libc::c_int = arg.arg::<libc::c_int>();
                            result = fcntl(fd, action, x);
                        }
                        1031 => {
                            let x: libc::c_int = arg.arg::<libc::c_int>();
                            result = fcntl(fd, action, x);
                        }
                        1024 | 10 => {
                            let x: libc::c_int = arg.arg::<libc::c_int>();
                            result = fcntl(fd, action, x);
                        }
                        _ => {}
                    }
                }
                _ => {
                    let mut p: *mut libc::c_void = arg.arg::<*mut libc::c_void>();
                    result = fcntl(fd, action, p);
                }
            }
        }
    }
    return result;
}
unsafe extern "C" fn rpl_fcntl_DUPFD(
    mut fd: libc::c_int,
    mut target: libc::c_int,
) -> libc::c_int {
    let mut result: libc::c_int = 0;
    result = fcntl(fd, 0 as libc::c_int, target);
    return result;
}
static mut have_dupfd_cloexec: libc::c_int = 0;
unsafe extern "C" fn rpl_fcntl_DUPFD_CLOEXEC(
    mut fd: libc::c_int,
    mut target: libc::c_int,
) -> libc::c_int {
    let mut result: libc::c_int = 0;
    if 0 as libc::c_int <= have_dupfd_cloexec {
        result = fcntl(fd, 1030 as libc::c_int, target);
        if 0 as libc::c_int <= result || *__errno_location() != 22 as libc::c_int {
            have_dupfd_cloexec = 1 as libc::c_int;
        } else {
            result = rpl_fcntl_DUPFD(fd, target);
            if result >= 0 as libc::c_int {
                have_dupfd_cloexec = -(1 as libc::c_int);
            }
        }
    } else {
        result = rpl_fcntl_DUPFD(fd, target);
    }
    if 0 as libc::c_int <= result && have_dupfd_cloexec == -(1 as libc::c_int) {
        let mut flags: libc::c_int = fcntl(result, 1 as libc::c_int);
        if flags < 0 as libc::c_int
            || fcntl(result, 2 as libc::c_int, flags | 1 as libc::c_int)
                == -(1 as libc::c_int)
        {
            let mut saved_errno: libc::c_int = *__errno_location();
            close(result);
            *__errno_location() = saved_errno;
            result = -(1 as libc::c_int);
        }
    }
    return result;
}
unsafe extern "C" fn run_static_initializers() {
    have_dupfd_cloexec = if 0 as libc::c_int != 0 {
 