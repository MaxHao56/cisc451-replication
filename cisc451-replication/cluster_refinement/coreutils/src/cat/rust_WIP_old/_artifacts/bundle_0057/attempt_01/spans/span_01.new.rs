pub fn rpl_copy_file_range(
    infd: libc::c_int,
    pinoff: *mut off_t,
    outfd: libc::c_int,
    poutoff: *mut off_t,
    length: size_t,
    flags: libc::c_uint,
) -> ssize_t {
    static OK: std::sync::OnceLock<libc::c_schar> = std::sync::OnceLock::new();
    let ok = OK.get_or_init(|| {
        let mut name: utsname = utsname {
            sysname: [0; 65],
            nodename: [0; 65],
            release: [0; 65],
            version: [0; 65],
            machine: [0; 65],
            domainname: [0; 65],
        };
        unsafe { uname(&mut name) };
        let p: *mut libc::c_char = (name.release).as_mut_ptr();
        let result = unsafe {
            if *p.offset(1 as libc::c_int as isize) as libc::c_int != '.' as i32
                || ('5' as i32) < *p.offset(0 as libc::c_int as isize) as libc::c_int
                || *p.offset(0 as libc::c_int as isize) as libc::c_int == '5' as i32
                    && (*p.offset(3 as libc::c_int as isize) as libc::c_int != '.' as i32
                        || ('2' as i32)
                            < *p.offset(2 as libc::c_int as isize) as libc::c_int)
            {
                1 as libc::c_int
            } else {
                -(1 as libc::c_int)
            }
        } as libc::c_schar;
        result
    });

    if (0 as libc::c_int) < *ok as libc::c_int {
 