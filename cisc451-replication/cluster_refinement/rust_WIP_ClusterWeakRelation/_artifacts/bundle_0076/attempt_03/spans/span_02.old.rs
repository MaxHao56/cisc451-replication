unsafe extern "C" fn str2signum(mut signame: *const libc::c_char) -> libc::c_int {
    if (*signame as libc::c_uint).wrapping_sub('0' as i32 as libc::c_uint)
        <= 9 as libc::c_int as libc::c_uint
    {
        let mut endp: *mut libc::c_char = 0 as *mut libc::c_char;
        let mut n: libc::c_long = strtol(signame, &mut endp, 10 as libc::c_int);
        if *endp == 0
            && n
                <= (64 as libc::c_int + 1 as libc::c_int - 1 as libc::c_int)
                    as libc::c_long
        {
            return n as libc::c_int;
        }
    } else {
        let mut i: libc::c_uint = 0;
        i = 0 as libc::c_int as libc::c_uint;
        while (i as libc::c_ulong)
            < (::core::mem::size_of::<[numname; 35]>() as libc::c_ulong)
                .wrapping_div(::core::mem::size_of::<numname>() as libc::c_ulong)
        {
            if strcmp((numname_table[i as usize].name).as_ptr(), signame)
                == 0 as libc::c_int
            {
                return numname_table[i as usize].num;
            }
            i = i.wrapping_add(1);
            i;
        }
        let mut endp_0: *mut libc::c_char = 0 as *mut libc::c_char;
        let mut rtmin: libc::c_int = __libc_current_sigrtmin();
        let mut rtmax: libc::c_int = __libc_current_sigrtmax();
        if (0 as libc::c_int) < rtmin
            && strncmp(
                signame,
                b"RTMIN\0" as *const u8 as *const libc::c_char,
                5 as libc::c_int as libc::c_ulong,
            ) == 0 as libc::c_int
        {
            let mut n_0: libc::c_long = strtol(
                signame.offset(5 as libc::c_int as isize),
                &mut endp_0,
                10 as libc::c_int,
            );
            if *endp_0 == 0 && 0 as libc::c_int as libc::c_long <= n_0
                && n_0 <= (rtmax - rtmin) as libc::c_long
            {
                return (rtmin as libc::c_long + n_0) as libc::c_int;
            }
        } else if (0 as libc::c_int) < rtmax
            && strncmp(
                signame,
                b"RTMAX\0" as *const u8 as *const libc::c_char,
                5 as libc::c_int as libc::c_ulong,
            ) == 0 as libc::c_int
        {
            let mut n_1: libc::c_long = strtol(
                signame.offset(5 as libc::c_int as isize),
                &mut endp_0,
                10 as libc::c_int,
            );
            if *endp_0 == 0 && (rtmin - rtmax) as libc::c_long <= n_1
                && n_1 <= 0 as libc::c_int as libc::c_long
            {
                return (rtmax as libc::c_long + n_1) as libc::c_int;
            }
        }
    }
    return -(1 as libc::c_int);
}