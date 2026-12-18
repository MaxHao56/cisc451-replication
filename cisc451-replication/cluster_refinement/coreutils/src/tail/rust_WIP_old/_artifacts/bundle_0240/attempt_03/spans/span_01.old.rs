unsafe extern "C" fn pipe_bytes(
    mut pretty_filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_bytes: uintmax_t,
    mut read_pos: *mut uintmax_t,
) -> bool {
    let mut first: *mut CBUFFER = 0 as *mut CBUFFER;
    let mut last: *mut CBUFFER = 0 as *mut CBUFFER;
    let mut tmp: *mut CBUFFER = 0 as *mut CBUFFER;
    let mut i: size_t = 0;
    let mut total_bytes: size_t = 0 as libc::c_int as size_t;
    let mut ok: bool = 1 as libc::c_int != 0;
    let mut n_read: size_t = 0;
    last = xmalloc(::core::mem::size_of::<CBUFFER>() as libc::c_ulong) as *mut CBUFFER;
    first = last;
    (*first).nbytes = 0 as libc::c_int as size_t;
    (*first).next = 0 as *mut charbuffer;
    tmp = xmalloc(::core::mem::size_of::<CBUFFER>() as libc::c_ulong) as *mut CBUFFER;
    loop {
        n_read = safe_read(
            fd,
            ((*tmp).buffer).as_mut_ptr() as *mut libc::c_void,
            8192 as libc::c_int as size_t,
        );
        if n_read == 0 as libc::c_int as libc::c_ulong
            || n_read == -(1 as libc::c_int) as size_t
        {
            break;
        }
        *read_pos = (*read_pos as libc::c_ulong).wrapping_add(n_read) as uintmax_t
            as uintmax_t;
        (*tmp).nbytes = n_read;
        (*tmp).next = 0 as *mut charbuffer;
        total_bytes = (total_bytes as libc::c_ulong).wrapping_add((*tmp).nbytes)
            as size_t as size_t;
        if ((*tmp).nbytes).wrapping_add((*last).nbytes)
            < 8192 as libc::c_int as libc::c_ulong
        {
            memcpy(
                &mut *((*last).buffer).as_mut_ptr().offset((*last).nbytes as isize)
                    as *mut libc::c_char as *mut libc::c_void,
                ((*tmp).buffer).as_mut_ptr() as *const libc::c_void,
                (*tmp).nbytes,
            );
            (*last)
                .nbytes = ((*last).nbytes as libc::c_ulong).wrapping_add((*tmp).nbytes)
                as size_t as size_t;
        } else {
            (*last).next = tmp;
            last = (*last).next;
            if total_bytes.wrapping_sub((*first).nbytes) > n_bytes {
                tmp = first;
                total_bytes = (total_bytes as libc::c_ulong)
                    .wrapping_sub((*first).nbytes) as size_t as size_t;
                first = (*first).next;
            } else {
                tmp = xmalloc(::core::mem::size_of::<CBUFFER>() as libc::c_ulong)
                    as *mut CBUFFER;
            }
        }
    }
    free(tmp as *mut libc::c_void);
    if n_read == -(1 as libc::c_int) as size_t {
        if 0 != 0 {
            error(
                0 as libc::c_int,
                *__errno_location(),
                gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                quotearg_style(shell_escape_always_quoting_style, pretty_filename),
            );
            if 0 as libc::c_int != 0 as libc::c_int {
                unreachable!();
            } else {};
        } else {
            ({
                let __errstatus: libc::c_int = 0 as libc::c_int;
                error(
                    __errstatus,
                    *__errno_location(),
                    gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                    quotearg_style(shell_escape_always_quoting_style, pretty_filename),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
            ({
                let __errstatus: libc::c_int = 0 as libc::c_int;
                error(
                    __errstatus,
                    *__errno_location(),
                    gettext(b"error reading %s\0" as *const u8 as *const libc::c_char),
                    quotearg_style(shell_escape_always_quoting_style, pretty_filename),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                } else {};
                
            });
        };
        ok = 0 as libc::c_int != 0;
    } else {
        tmp = first;
        while total_bytes.wrapping_sub((*tmp).nbytes) > n_bytes {
            total_bytes = (total_bytes as libc::c_ulong).wrapping_sub((*tmp).nbytes)
                as size_t as size_t;
            tmp = (*tmp).next;
        }
        if total_bytes > n_bytes {
            i = total_bytes.wrapping_sub(n_bytes);
        } else {
            i = 0 as libc::c_int as size_t;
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