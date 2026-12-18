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
    first = last;
    (*first).nbytes = 0;
    (*first).next = std::ptr::null_mut();

    tmp = xmalloc(std::mem::size_of::<CBUFFER>() as libc::c_ulong) as *mut CBUFFER;

    loop {
        n_read = safe_read(
            fd,
            ((*tmp).buffer).as_mut_ptr() as *mut libc::c_void,
            8192 as size_t,
        );

        if n_read == 0 || (n_read as uintmax_t) == uintmax_t::MAX {
            break;
        }

        *read_pos = (*read_pos).wrapping_add(n_read as uintmax_t);
        (*tmp).nbytes = n_read;
        (*tmp).next = std::ptr::null_mut();
        total_bytes = total_bytes.wrapping_add((*tmp).nbytes);

        if ((*tmp).nbytes).wrapping_add((*last).nbytes) < 8192 {
            memcpy(
                &mut *((*last).buffer).as_mut_ptr().offset((*last).nbytes as isize)
                    as *mut libc::c_char as *mut libc::c_void,
                ((*tmp).buffer).as_ptr() as *const libc::c_void,
                (*tmp).nbytes,
            );
            (*last).nbytes = (*last).nbytes.wrapping_add((*tmp).nbytes);
        } else {
            (*last).next = tmp;
            last = (*last).next;

            if total_bytes.wrapping_sub((*first).nbytes) > n_bytes {
                tmp = first;
                total_bytes = total_bytes.wrapping_sub((*first).nbytes);
                first = (*first).next;
            } else {
                tmp = xmalloc(std::mem::size_of::<CBUFFER>() as libc::c_ulong)
                    as *mut CBUFFER;
            }
        }
    }

    free(tmp as *mut libc::c_void);

    if (n_read as uintmax_t) == uintmax_t::MAX {
        let errstatus: libc::c_int = 0;
        error(
            errstatus,
            *__errno_location(),
            gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
            quotearg_style(shell_escape_always_quoting_style, pretty_filename),
        );
        error(
            errstatus,
            *__errno_location(),
            gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
            quotearg_style(shell_escape_always_quoting_style, pretty_filename),
        );
        ok = false;
    } else {
        tmp = first;
        while total_bytes.wrapping_sub((*tmp).nbytes) > n_bytes {
            total_bytes = total_bytes.wrapping_sub((*tmp).nbytes);
            tmp = (*tmp).next;
        }

        if total_bytes > n_bytes {
            i = total_bytes.wrapping_sub(n_bytes);
        } else {
            i = 0;
        }

        xwrite_stdout(
            &mut *((*tmp).buffer).as_mut_ptr().offset(i as isize),
            ((*tmp).nbytes).wrapping_sub(i),
        );

        tmp = (*tmp).next;
        while !tmp.is_null() {
            xwrite_stdout(((*tmp).buffer).as_mut_ptr(), (*tmp).nbytes);
            tmp = (*tmp).next;
        }
    }

    while !first.is_null() {
        tmp = (*first).next;
        free(first as *mut libc::c_void);
        first = tmp;
    }

    return ok;
}
unsafe extern "C" fn start_bytes(
    mut pretty_filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_bytes: uintmax_t,
    mut read_pos: *mut uintmax_t,
) -> libc::c_int {
    let mut buffer: [libc::c_char; 8192] = [0; 8192];
    while (0 as libc::c_int as libc::c_ulong) < n_bytes {
        let mut bytes_read: size_t = safe_read(
            fd,
            buffer.as_mut_ptr() as *mut libc::c_void,
            8192 as libc::c_int as size_t,
        );
        if bytes_read == 0 as libc::c_int as libc::c_ulong {
            return -(1 as libc::c_int);
        }
        if bytes_read == -(1 as libc::c_int) as size_t {
            if 0 != 0 {
                error(
                    0 as libc::c_int,
 