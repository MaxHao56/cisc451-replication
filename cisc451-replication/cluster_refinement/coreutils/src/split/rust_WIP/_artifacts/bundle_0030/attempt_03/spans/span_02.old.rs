unsafe extern "C" fn copy_to_tmpfile(
    mut fd: libc::c_int,
    mut buf: *mut libc::c_char,
    mut bufsize: idx_t,
) -> off_t {
    let mut tmp: *mut FILE = 0 as *mut FILE;
    if !temp_stream(&mut tmp, 0 as *mut *mut libc::c_char) {
        return -(1 as libc::c_int) as off_t;
    }
    let mut copied: off_t = 0 as libc::c_int as off_t;
    let mut r: off_t = 0;
    loop {
        r = read(fd, buf as *mut libc::c_void, bufsize as size_t);
        if !((0 as libc::c_int as libc::c_long) < r) {
            break;
        }
        if fwrite_unlocked(
            buf as *const libc::c_void,
            1 as libc::c_int as size_t,
            r as size_t,
            tmp,
        ) != r as libc::c_ulong
        {
            return -(1 as libc::c_int) as off_t;
        }
        let (fresh2, fresh3) = copied.overflowing_add(r);
        *(&mut copied as *mut off_t) = fresh2;
        if fresh3 {
            *__errno_location() = 75 as libc::c_int;
            return -(1 as libc::c_int) as off_t;
        }
    }
    if r < 0 as libc::c_int as libc::c_long {
        return r;
    }
    r = dup2(fileno(tmp), fd) as off_t;
    if r < 0 as libc::c_int as libc::c_long {
        return r;
    }
    if rpl_fclose(tmp) < 0 as libc::c_int {
        return -(1 as libc::c_int) as off_t;
    }
    return copied;
}