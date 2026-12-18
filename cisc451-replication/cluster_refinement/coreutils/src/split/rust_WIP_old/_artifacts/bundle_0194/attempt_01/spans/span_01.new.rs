unsafe extern "C" fn copy_to_tmpfile(
    mut fd: libc::c_int,
    mut buf: *mut libc::c_char,
    mut bufsize: idx_t,
) -> off_t {
    let mut tmp: *mut FILE = std::ptr::null_mut();
    if !temp_stream(&mut tmp, std::ptr::null_mut()) {
        return -1;
    }
    let mut copied: off_t = 0;
    let mut r: off_t = 0;
    loop {
        r = read(fd, buf as *mut libc::c_void, bufsize as size_t);
        if !(0 < r) {
            break;
        }
        if fwrite_unlocked(
            buf as *const libc::c_void,
            1 as size_t,
            r as size_t,
            tmp,
        ) != r as libc::c_ulong
        {
            return -1;
        }
        copied = match copied.overflowing_add(r) {
            (val, false) => val,
            (_, true) => {
                *__errno_location() = 75;
                return -1;
            }
        };
    }
    if r < 0 {
        return r;
    }
    r = dup2(fileno(tmp), fd) as off_t;
    if r < 0 {
        return r;
    }
    if rpl_fclose(tmp) < 0 {
        return -1;
    }
 