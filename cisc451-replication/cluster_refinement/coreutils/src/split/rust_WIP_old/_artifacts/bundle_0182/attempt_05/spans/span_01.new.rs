unsafe extern "C" fn input_file_size(
    mut fd: libc::c_int,
    mut st: *const stat,
    mut buf: *mut libc::c_char,
    mut bufsize: idx_t,
) -> off_t {
    let mut size: off_t = 0;
    loop {
        let n_read: ssize_t = read(
            fd,
            buf.offset(size as isize) as *mut libc::c_void,
            (bufsize - size) as size_t,
        );
        if n_read <= 0 {
            return if n_read < 0 { n_read } else { size };
        }
        size += n_read;
        if !(size < bufsize) {
            break;
        }
    }

    let mut cur: off_t = 0;
    let mut end: off_t = 0;
    if usable_st_size(st) != 0 && (*st).st_size < size {
        let mut tmpbuf: *mut libc::c_char = xmalloc(bufsize as size_t) as *mut libc::c_char;
        end = copy_to_tmpfile(fd, tmpbuf, bufsize);
        free(tmpbuf as *mut libc::c_void);
        if end < 0 {
            return end;
        }
        cur = 0;
    } else if {
        cur = lseek(fd, 0, 1);
        let cur_lt_0 = cur < 0;
        cur_lt_0
    } || cur < size
        || {
            end = lseek(fd, 0, 2);
            let end_lt_0 = end < 0;
            end_lt_0
        }
    {
        let mut tmpbuf: *mut libc::c_char = xmalloc(bufsize as size_t) as *mut libc::c_char;
        end = copy_to_tmpfile(fd, tmpbuf, bufsize);
        free(tmpbuf as *mut libc::c_void);
        if end < 0 {
            return end;
        }
        cur = 0;
    }

    if end
        == (if (0 as libc::c_int as off_t) < -(1 as libc::c_int) as off_t {
            -(1 as libc::c_int) as off_t
        } else {
            (((1 as libc::c_int as off_t)
                << (::core::mem::size_of::<off_t>() as libc::c_ulong)
                    .wrapping_mul(8 as libc::c_int as libc::c_ulong)
                    .wrapping_sub(2 as libc::c_int as libc::c_ulong))
                - 1 as libc::c_int as libc::c_long) * 2 as libc::c_int as libc::c_long
                + 1 as libc::c_int as libc::c_long
        })
        || cur < end
            && {
                let (fresh4, fresh5) = size.overflowing_add(end - cur);
                size = fresh4;
                fresh5 as libc::c_int != 0
            }
    {
 