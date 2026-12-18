pub unsafe extern "C" fn path_search(
    mut tmpl: *mut libc::c_char,
    mut tmpl_len: size_t,
    mut dir: *const libc::c_char,
    mut pfx: *const libc::c_char,
    mut try_tmpdir: bool,
) -> libc::c_int {
    let mut d: *const libc::c_char = 0 as *const libc::c_char;
    let mut dlen: size_t = 0;
    let mut plen: size_t = 0;
    let mut add_slash: bool = false;
    if pfx.is_null() || *pfx.offset(0 as libc::c_int as isize) == 0 {
        pfx = b"file\0" as *const u8 as *const libc::c_char;
        plen = 4 as libc::c_int as size_t;
    } else {
        plen = strlen(pfx);
        if plen > 5 as libc::c_int as libc::c_ulong {
            plen = 5 as libc::c_int as size_t;
        }
    }
    if try_tmpdir {
        d = secure_getenv(b"TMPDIR\0" as *const u8 as *const libc::c_char);
        if !d.is_null() && direxists(d) as libc::c_int != 0 {
            dir = d;
        } else if !(!dir.is_null() && direxists(dir) as libc::c_int != 0) {
            dir = 0 as *const libc::c_char;
        }
    }
    if dir.is_null() {
        if direxists(b"/tmp\0" as *const u8 as *const libc::c_char) {
            dir = b"/tmp\0" as *const u8 as *const libc::c_char;
        } else if strcmp(
            b"/tmp\0" as *const u8 as *const libc::c_char,
            b"/tmp\0" as *const u8 as *const libc::c_char,
        ) != 0 as libc::c_int
            && direxists(b"/tmp\0" as *const u8 as *const libc::c_char) as libc::c_int
                != 0
        {
            dir = b"/tmp\0" as *const u8 as *const libc::c_char;
        } else {
            *__errno_location() = 2 as libc::c_int;
            return -(1 as libc::c_int);
        }
    }
    dlen = strlen(dir);
    add_slash = dlen != 0 as libc::c_int as libc::c_ulong
        && !(*dir.offset(dlen.wrapping_sub(1 as libc::c_int as libc::c_ulong) as isize)
            as libc::c_int == '/' as i32);
    if tmpl_len
        < dlen
            .wrapping_add(add_slash as libc::c_ulong)
            .wrapping_add(plen)
            .wrapping_add(6 as libc::c_int as libc::c_ulong)
            .wrapping_add(1 as libc::c_int as libc::c_ulong)
    {
        *__errno_location() = 22 as libc::c_int;
        return -(1 as libc::c_int);
    }
    memcpy(tmpl as *mut libc::c_void, dir as *const libc::c_void, dlen);
    sprintf(
        tmpl.offset(dlen as isize),
        &*(b"/%.*sXXXXXX\0" as *const u8 as *const libc::c_char)
            .offset(!add_slash as libc::c_int as isize) as *const libc::c_char,
        plen as libc::c_int,
        pfx,
    );
    return 0 as libc::c_int;
}