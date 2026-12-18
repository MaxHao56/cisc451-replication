pub unsafe extern "C" fn readlinebuffer_delim(
    mut linebuffer: *mut linebuffer,
    mut stream: *mut FILE,
    mut delimiter: libc::c_char,
) -> *mut linebuffer {
    let mut c: libc::c_int = 0;
    let mut buffer: *mut libc::c_char = (*linebuffer).buffer;
    let mut p: *mut libc::c_char = (*linebuffer).buffer;
    let mut end: *mut libc::c_char = buffer.offset((*linebuffer).size as isize);
    if feof_unlocked(stream) != 0 {
        return 0 as *mut linebuffer;
    }
    loop {
        c = getc_unlocked(stream);
        if c == -(1 as libc::c_int) {
            if p == buffer || ferror_unlocked(stream) != 0 {
                return 0 as *mut linebuffer;
            }
            if *p.offset(-(1 as libc::c_int) as isize) as libc::c_int
                == delimiter as libc::c_int
            {
                break;
            }
            c = delimiter as libc::c_int;
        }
        if p == end {
            let mut oldsize: idx_t = (*linebuffer).size;
            buffer = xpalloc(
                buffer as *mut libc::c_void,
                &mut (*linebuffer).size,
                1 as libc::c_int as idx_t,
                -(1 as libc::c_int) as ptrdiff_t,
                1 as libc::c_int as idx_t,
            ) as *mut libc::c_char;
            p = buffer.offset(oldsize as isize);
            (*linebuffer).buffer = buffer;
            end = buffer.offset((*linebuffer).size as isize);
        }
        let fresh0 = p;
        p = p.offset(1);
        *fresh0 = c as libc::c_char;
        if !(c != delimiter as libc::c_int) {
            break;
        }
    }
    (*linebuffer).length = p.offset_from(buffer) as libc::c_long;
    return linebuffer;
}