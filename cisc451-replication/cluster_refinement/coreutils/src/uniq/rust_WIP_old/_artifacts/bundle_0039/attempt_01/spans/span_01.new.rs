pub unsafe extern "C" fn freopen_safer(
    mut name: *const libc::c_char,
    mut mode: *const libc::c_char,
    mut f: *mut FILE,
) -> *mut FILE {
    let mut protect_in: bool = false;
    let mut protect_out: bool = false;
    let mut protect_err: bool = false;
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
            if dup2(2, 2) != 2 {
                protect_err = true;
            }
            current_block_8 = 8409498848974359248;
        }
    }
    match current_block_8 {
        8409498848974359248 => {
            if dup2(1, 1) != 1 {
                protect_out = true;
            }
            current_block_8 = 878006807312935268;
        }
        _ => {}
    }
    match current_block_8 {
        878006807312935268 => {
            if dup2(0, 0) != 0 {
                protect_in = true;
            }
        }
        _ => {}
    }
    if protect_in {
        if !protect_fd(0) {
            f = std::ptr::null_mut();
        }
    } else if protect_out {
        if !protect_fd(1) {
            f = std::ptr::null_mut();
        }
    } else if protect_err {
        if !protect_fd(2) {
            f = std::ptr::null_mut();
        }
    } else {
        f = freopen(name, mode, f);
    }
    saved_errno = *__errno_location();
    if protect_err {
        close(2);
    }
    if protect_out {
        close(1);
    }
    if protect_in {
 