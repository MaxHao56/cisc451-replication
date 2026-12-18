unsafe extern "C" fn pipe_lines(
    mut pretty_filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_lines: uintmax_t,
    mut read_pos: *mut uintmax_t,
) -> bool {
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

        if n_read == 0 || n_read == (-1i32) as size_t {
            break;
        }

        (*tmp).nbytes = n_read;
        *read_pos = (*read_pos).wrapping_add(n_read as uintmax_t);
        (*tmp).nlines = 0;
        (*tmp).next = std::ptr::null_mut();

        let mut buffer_end: *const libc::c_char =
            ((*tmp).buffer).as_mut_ptr().offset(n_read as isize);
        let mut p: *const libc::c_char = ((*tmp).buffer).as_mut_ptr();

        loop {
            p = memchr(
                p as *const libc::c_void,
                line_end as libc::c_int,
                buffer_end.offset_from(p) as libc::c_long as libc::c_ulong,
            ) as *const libc::c_char;

            if p.is_null() {
                break;
            }

            p = p.offset(1);
            (*tmp).nlines = (*tmp).nlines.wrapping_add(1);
        }

        total_lines = total_lines.wrapping_add((*tmp).nlines);

        if ((*tmp).nbytes).wrapping_add((*last).nbytes) < 8192 {
            memcpy(
                &mut *((*last).buffer).as_mut_ptr().offset((*last).nbytes as isize)
                    as *mut libc::c_char as *mut libc::c_void,
                ((*tmp).buffer).as_mut_ptr() as *const libc::c_void,
                (*tmp).nbytes,
            );
            (*last).nbytes = ((*last).nbytes).wrapping_add((*tmp).nbytes);
            (*last).nlines = ((*last).nlines).wrapping_add((*tmp).nlines);
        } else {
            (*last).next = tmp;
            last = (*last).next;

            if total_lines.wrapping_sub((*first).nlines) > n_lines {
                tmp = first;
                total_lines = total_lines.wrapping_sub((*first).nlines);
                first = (*first).next;
            } else {
                tmp = xmalloc(std::mem::size_of::<LBUFFER>() as libc::c_ulong)
                    as *mut LBUFFER;
            }
        }
    }

    free(tmp as *mut libc::c_void);

    if n_read == (-1i32) as size_t {
        if 0 != 0 {
            error(
                0,
                *__errno_location(),
                gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                quotearg_style(shell_escape_always_quoting_style, pretty_filename),
            );
        } else {
            let __errstatus: libc::c_int = 0;
            error(
                __errstatus,
                *__errno_location(),
                gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                quotearg_style(shell_escape_always_quoting_style, pretty_filename),
            );
            let __errstatus: libc::c_int = 0;
            error(
                __errstatus,
                *__errno_location(),
                gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                quotearg_style(shell_escape_always_quoting_style, pretty_filename),
            );
        };
        ok = false;
    } else if !((*last).nbytes == 0) {
        if !(n_lines == 0) {
            if (*last).buffer[((*last).nbytes).wrapping_sub(1) as usize] as libc::c_int
                != line_end as libc::c_int
            {
                (*last).nlines = (*last).nlines.wrapping_add(1);
                total_lines = total_lines.wrapping_add(1);
            }

            tmp = first;
            while total_lines.wrapping_sub((*tmp).nlines) > n_lines {
                total_lines = total_lines.wrapping_sub((*tmp).nlines);
                tmp = (*tmp).next;
            }

            let mut beg: *const libc::c_char = ((*tmp).buffer).as_mut_ptr();
            let mut buffer_end_0: *const libc::c_char =
                ((*tmp).buffer).as_mut_ptr().offset((*tmp).nbytes as isize);

            if total_lines > n_lines {
                let mut j: size_t = total_lines.wrapping_sub(n_lines);
                while j != 0 {
                    beg = rawmemchr(beg as *const libc::c_void, line_end as libc::c_int)
                        as *const libc::c_char;
                    beg = beg.offset(1);
                    j = j.wrapping_sub(1);
                }
            }

            xwrite_stdout(beg, buffer_end_0.offset_from(beg) as libc::c_long as size_t);

            tmp = (*tmp).next;
            while !tmp.is_null() {
                xwrite_stdout(((*tmp).buffer).as_mut_ptr(), (*tmp).nbytes);
                tmp = (*tmp).next;
            }
        }
    }

    while !first.is_null() {
        tmp = (*first).next;
        free(first as *mut libc::c_void);
        first = tmp;
    }

    return ok;
}
unsafe extern "C" fn pipe_bytes(
    mut pretty_filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_bytes: uintmax_t,
    mut read_pos: *mut uintmax_t,
) -> bool {
    let mut first: *mut CBUFFER = std::ptr::null_mut();
    let mut last: *mut CBUFFER = std::ptr::null_mut();
    let mut tmp: *mut CBUFFER = std::ptr::null_mut();
    let mut i: size_t = 0;
    let mut total_bytes: size_t = 0;
    let mut ok: bool = true;
    let mut n_read: size_t = 0;

    last = xmalloc(std::mem::size_of::<CBUFFER>() as libc::c_ulong) as *mut CBUFFER;
 