pub unsafe extern "C" fn freopen_safer(
    mut name: *const libc::c_char,
    mut mode: *const libc::c_char,
    mut f: *mut FILE,
) -> *mut FILE {
    let mut protect_in: bool = 0 as libc::c_int != 0;
    let mut protect_out: bool = 0 as libc::c_int != 0;
    let mut protect_err: bool = 0 as libc::c_int != 0;
    let mut saved_errno: libc::c_int = 0;
    let mut current_block_8: u64;
    match fileno(f) {
        2 => {
            current_block_8 = 8409498848974359248;
        }
        1 => {
            current_block_8 = 878006807312935268;
        }
        0 => {
            current_block_8 = 2868539653012386629;
        }
        _ => {
            if dup2(2 as libc::c_int, 2 as libc::c_int) != 2 as libc::c_int {
                protect_err = 1 as libc::c_int != 0;
            }
            current_block_8 = 8409498848974359248;
        }
    }
    match current_block_8 {
        8409498848974359248 => {
            if dup2(1 as libc::c_int, 1 as libc::c_int) != 1 as libc::c_int {
                protect_out = 1 as libc::c_int != 0;
            }
            current_block_8 = 878006807312935268;
        }
        _ => {}
    }
    match current_block_8 {
        878006807312935268 => {
            if dup2(0 as libc::c_int, 0 as libc::c_int) != 0 as libc::c_int {
                protect_in = 1 as libc::c_int != 0;
            }
        }
        _ => {}
    }
    if protect_in as libc::c_int != 0 && !protect_fd(0 as libc::c_int) {
        f = 0 as *mut FILE;
    } else if protect_out as libc::c_int != 0 && !protect_fd(1 as libc::c_int) {
        f = 0 as *mut FILE;
    } else if protect_err as libc::c_int != 0 && !protect_fd(2 as libc::c_int) {
        f = 0 as *mut FILE;
    } else {
        f = freopen(name, mode, f);
    }
    saved_errno = *__errno_location();
    if protect_err {
        close(2 as libc::c_int);
    }
    if protect_out {
        close(1 as libc::c_int);
    }
    if protect_in {
        close(0 as libc::c_int);
    }
    if f.is_null() {
        *__errno_location() = saved_errno;
    }
    return f;
}