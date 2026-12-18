pub unsafe extern "C" fn path_search(
    mut tmpl: *mut libc::c_char,
    mut tmpl_len: size_t,
    mut dir: *const libc::c_char,
    mut pfx: *const libc::c_char,
    mut try_tmpdir: bool,
) -> libc::c_int {
    let mut d: *const libc::c_char = std::ptr::null();
    let mut dlen: size_t = 0;
    let mut plen: size_t = 0;
    let mut add_slash: bool = false;

    let default_pfx = b"file\0".as_ptr() as *const libc::c_char;

    if pfx.is_null() || *pfx.offset(0) == 0 {
        pfx = default_pfx;
        plen = 4;
    } else {
        plen = strlen(pfx);
        if plen > 5 {
            plen = 5;
        }
    }

    if try_tmpdir {
        d = secure_getenv(b"TMPDIR\0".as_ptr() as *const libc::c_char);
        if !d.is_null() && direxists(d) != 0 {
            dir = d;
        } else if !(!dir.is_null() && direxists(dir) != 0) {
            dir = std::ptr::null();
        }
    }

    if dir.is_null() {
        if direxists(b"/tmp\0".as_ptr() as *const libc::c_char) != 0 {
            dir = b"/tmp\0".as_ptr() as *const libc::c_char;
        } else if strcmp(
            b"/tmp\0".as_ptr() as *const libc::c_char,
            b"/tmp\0".as_ptr() as *const libc::c_char,
        ) != 0
            && direxists(b"/tmp\0".as_ptr() as *const libc::c_char) != 0
        {
            dir = b"/tmp\0".as_ptr() as *const libc::c_char;
        } else {
            *__errno_location() = 2;
            return -1;
        }
    }

    dlen = strlen(dir);
    add_slash = dlen != 0
        && *dir.offset(dlen.wrapping_sub(1) as isize) as libc::c_int != '/' as i32;

    if tmpl_len
        < dlen
            .wrapping_add(add_slash as libc::c_ulong)
            .wrapping_add(plen)
            .wrapping_add(6)
            .wrapping_add(1)
    {
        *__errno_location() = 22;
        return -1;
    }

    memcpy(tmpl as *mut libc::c_void, dir as *const libc::c_void, dlen);

    let format_string: *const u8 = if !add_slash {
 