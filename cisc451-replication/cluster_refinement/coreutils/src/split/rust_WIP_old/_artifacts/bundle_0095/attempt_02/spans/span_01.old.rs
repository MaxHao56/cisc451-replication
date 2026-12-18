pub unsafe extern "C" fn sig2str(
    mut signum: libc::c_int,
    mut signame: *mut libc::c_char,
) -> libc::c_int {
    let mut i: libc::c_uint = 0;
    i = 0 as libc::c_int as libc::c_uint;
    while (i as libc::c_ulong)
        < (::core::mem::size_of::<[numname; 35]>() as libc::c_ulong)
            .wrapping_div(::core::mem::size_of::<numname>() as libc::c_ulong)
    {
        if numname_table[i as usize].num == signum {
            strcpy(signame, (numname_table[i as usize].name).as_ptr());
            return 0 as libc::c_int;
        }
        i = i.wrapping_add(1);
        i;
    }
    let mut rtmin: libc::c_int = __libc_current_sigrtmin();
    let mut rtmax: libc::c_int = __libc_current_sigrtmax();
    let mut base: libc::c_int = 0;
    let mut delta: libc::c_int = 0;
    if !(rtmin <= signum && signum <= rtmax) {
        return -(1 as libc::c_int);
    }
    if signum <= rtmin + (rtmax - rtmin) / 2 as libc::c_int {
        strcpy(signame, b"RTMIN\0" as *const u8 as *const libc::c_char);
        base = rtmin;
    } else {
        strcpy(signame, b"RTMAX\0" as *const u8 as *const libc::c_char);
        base = rtmax;
    }
    delta = signum - base;
    if delta != 0 as libc::c_int {
        sprintf(
            signame.offset(5 as libc::c_int as isize),
            b"%+d\0" as *const u8 as *const libc::c_char,
            delta,
        );
    }
    return 0 as libc::c_int;
}