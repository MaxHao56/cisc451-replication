unsafe extern "C" fn elide_tail_lines_pipe(
    mut filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_elide: uintmax_t,
    mut current_pos: off_t,
) -> bool {
    let mut desired_pos: uintmax_t = current_pos as uintmax_t;
    let mut first: *mut LBUFFER = std::ptr::null_mut();
    let mut last: *mut LBUFFER = std::ptr::null_mut();
    let mut tmp: *mut LBUFFER = std::ptr::null_mut();
    let mut total_lines: size_t = 0;
    let mut ok: bool = true;
    let mut n_read: size_t = 0;

    last = xmalloc(std::mem::size_of::<LBUFFER>() as libc::c_ulong) as *mut LBUFFER;
    first = last;
    (*first).nlines = 0;
    (*first).nbytes = (*first).nlines;
    (*first).next = std::ptr::null_mut();

    tmp = xmalloc(std::mem::size_of::<LBUFFER>() as libc::c_ulong) as *mut LBUFFER;

    loop {
        n_read = safe_read(
            fd,
            ((*tmp).buffer).as_mut_ptr() as *mut libc::c_void,
            8192 as size_t,
        );

        if n_read == 0 || n_read == usize::MAX as size_t {
            break;
        }

        if n_elide == 0 {
            desired_pos = desired_pos.wrapping_add(n_read as uintmax_t);
            xwrite_stdout(((*tmp).buffer).as_mut_ptr(), n_read);
        } else {
            (*tmp).nbytes = n_read;
            (*tmp).nlines = 0;
            (*tmp).next = std::ptr::null_mut();

            let mut buffer_end: *mut libc::c_char =
                ((*tmp).buffer).as_mut_ptr().offset(n_read as isize);
            *buffer_end = line_end;

            let mut p: *const libc::c_char = ((*tmp).buffer).as_mut_ptr();
            loop {
                p = rawmemchr(p as *const libc::c_void, line_end as libc::c_int)
                    as *const libc::c_char;
                if p >= buffer_end as *const libc::c_char {
                    break;
                }
                p = p.offset(1);
                (*tmp).nlines = (*tmp).nlines.wrapping_add(1);
            }

            total_lines = total_lines.wrapping_add((*tmp).nlines);

            if (*tmp).nbytes.wrapping_add((*last).nbytes) < 8192 {
                memcpy(
                    &mut *((*last).buffer).as_mut_ptr().offset((*last).nbytes as isize)
                        as *mut libc::c_char as *mut libc::c_void,
                    ((*tmp).buffer).as_mut_ptr() as *const libc::c_void,
                    (*tmp).nbytes,
                );
                (*last).nbytes = (*last).nbytes.wrapping_add((*tmp).nbytes);
                (*last).nlines = (*last).nlines.wrapping_add((*tmp).nlines);
            } else {
                (*last).next = tmp;
                last = (*last).next;

                if n_elide < total_lines.wrapping_sub((*first).nlines) {
                    desired_pos = desired_pos.wrapping_add((*first).nbytes as uintmax_t);
                    xwrite_stdout(((*first).buffer).as_mut_ptr(), (*first).nbytes);
                    tmp = first;
                    total_lines = total_lines.wrapping_sub((*first).nlines);
                    first = (*first).next;
                } else {
                    tmp = xmalloc(std::mem::size_of::<LBUFFER>() as libc::c_ulong)
                        as *mut LBUFFER;
                }
            }
        }
    }

    free(tmp as *mut libc::c_void);

    if n_read == usize::MAX as size_t {
        let __errstatus: libc::c_int = 0;
        error(
            __errstatus,
            *__errno_location(),
            gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
            quotearg_style(shell_escape_always_quoting_style, filename),
        );
        ok = false;
    } else {
        if (*last).nbytes != 0
            && (*last).buffer[((*last).nbytes).wrapping_sub(1) as usize] as libc::c_int
                != line_end as libc::c_int
        {
            (*last).nlines = (*last).nlines.wrapping_add(1);
            total_lines = total_lines.wrapping_add(1);
        }

        tmp = first;
        while n_elide < total_lines.wrapping_sub((*tmp).nlines) {
            desired_pos = desired_pos.wrapping_add((*tmp).nbytes as uintmax_t);
            xwrite_stdout(((*tmp).buffer).as_mut_ptr(), (*tmp).nbytes);
            total_lines = total_lines.wrapping_sub((*tmp).nlines);
            tmp = (*tmp).next;
        }

        if n_elide < total_lines {
            let mut n: size_t = total_lines.wrapping_sub(n_elide);
            let mut buffer_end_0: *const libc::c_char =
                ((*tmp).buffer).as_mut_ptr().offset((*tmp).nbytes as isize);
            let mut p_0: *const libc::c_char = ((*tmp).buffer).as_mut_ptr();

            while n != 0 {
                let ptr = memchr(
                    p_0 as *const libc::c_void,
                    line_end as libc::c_int,
                    buffer_end_0.offset_from(p_0) as libc::c_long as libc::c_ulong,
                ) as *const libc::c_char;

                if ptr.is_null() {
                    break;
                }

                p_0 = ptr.offset(1);
                (*tmp).nlines = (*tmp).nlines.wrapping_add(1);
                n = n.wrapping_sub(1);
            }

            desired_pos = desired_pos.wrapping_add(
                p_0.offset_from(((*tmp).buffer).as_mut_ptr()) as libc::c_long as uintmax_t,
            );
            xwrite_stdout(
                ((*tmp).buffer).as_mut_ptr(),
                p_0.offset_from(((*tmp).buffer).as_mut_ptr()) as libc::c_long as size_t,
            );
        }
    }

    while !first.is_null() {
        tmp = (*first).next;
        free(first as *mut libc::c_void);
        first = tmp;
    }

    if current_pos >= 0
        && elseek(fd, desired_pos as off_t, 0, filename) < 0
    {
        ok = false;
    }

    return ok;
}
unsafe extern "C" fn elide_tail_lines_seekable(
    mut pretty_filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_lines: uintmax_t,
    mut start_pos: off_t,
    mut size: off_t,
) -> bool {
    let mut buffer: [libc::c_char; 8192] = [0; 8192];
    let mut bytes_read: size_t = 0;
    let mut pos: off_t = size;
    bytes_read = ((pos - start_pos) % 8192 as libc::c_int as libc::c_long) as size_t;
    if bytes_read == 0 {
        bytes_read = 8192;
    }
    pos = pos.wrapping_sub(bytes_read as off_t);
    if elseek(fd, pos, 0, pretty_filename) < 0 {
        return false;
    }
    bytes_read = safe_read(fd, buffer.as_mut_ptr() as *mut libc::c_void, bytes_read);
    if bytes_read == (usize::MAX as u64) as size_t {
        if false {
            error(
                0,
                *__errno_location(),
                gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                quotearg_style(shell_escape_always_quoting_style, pretty_filename),
            );
            if false {
                unreachable!();
            }
        } else {
            ({
                let __errstatus: libc::c_int = 0;
                error(
                    __errstatus,
                    *__errno_location(),
                    gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
 