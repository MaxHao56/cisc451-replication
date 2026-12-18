pub unsafe extern "C" fn argmatch_valid(
    arglist: *const *const libc::c_char,
    vallist: *const libc::c_void,
    valsize: size_t,
) {
    let mut i: size_t = 0;
    let mut last_val: *const libc::c_char = std::ptr::null();
    fputs_unlocked(
        gettext(b"Valid arguments are:\0" as *const u8 as *const libc::c_char),
        stderr,
    );
    i = 0;
    while !(*arglist.offset(i as isize)).is_null() {
        if i == 0
            || memcmp(
                last_val as *const libc::c_void,
                (vallist as *const libc::c_char).add(valsize.wrapping_mul(i).try_into().unwrap())
                    as *const libc::c_void,
                valsize,
            ) != 0
        {
            fprintf(
                stderr,
                b"\n  - %s\0" as *const u8 as *const libc::c_char,
                quote(*arglist.offset(i as isize)),
            );
            last_val = (vallist as *const libc::c_char).add(valsize.wrapping_mul(i).try_into().unwrap());
        } else {
            fprintf(
                stderr,
                b", %s\0" as *const u8 as *const libc::c_char,
                quote(*arglist.offset(i as isize)),
            );
        }
        i = i.wrapping_add(1);
    }
    putc_unlocked('\n' as i32, stderr);
}
#[no_mangle]
p