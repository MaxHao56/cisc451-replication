unsafe extern "C" fn parse_chunk(
    mut k_units: *mut intmax_t,
    mut n_units: *mut intmax_t,
    mut arg: *const libc::c_char,
) {
    let mut argend: *mut libc::c_char = 0 as *mut libc::c_char;
    let mut e: strtol_error = xstrtoimax(
        arg,
        &mut argend,
        10 as libc::c_int,
        n_units,
        b"\0" as *const u8 as *const libc::c_char,
    );
    if e as libc::c_uint == LONGINT_INVALID_SUFFIX_CHAR as libc::c_int as libc::c_uint
        && *argend as libc::c_int == '/' as i32
    {
        *k_units = *n_units;
        *n_units = parse_n_units(
            argend.offset(1 as libc::c_int as isize),
            b"\0" as *const u8 as *const libc::c_char,
            b"invalid number of chunks\0" as *const u8 as *const libc::c_char,
        );
        if !((0 as libc::c_int as libc::c_long) < *k_units && *k_units <= *n_units) {
            if 0 != 0 {
                error(
                    1 as libc::c_int,
                    0 as libc::c_int,
                    b"%s: %s\0" as *const u8 as *const libc::c_char,
                    gettext(
                        b"invalid chunk number\0" as *const u8 as *const libc::c_char,
                    ),
                    quote_mem(arg, argend.offset_from(arg) as libc::c_long as size_t),
                );
                if 1 as libc::c_int != 0 as libc::c_int {
                    unreachable!();
                } else {};
            } else {
                let __errstatus: libc::c_int = 1 as libc::c_int;
                error(
                    __errstatus,
                    0 as libc::c_int,
                    b"%s: %s\0" as *const u8 as *const libc::c_char,
                    gettext(
                        b"invalid chunk number\0" as *const u8 as *const libc::c_char,
                    ),
                    quote_mem(arg, argend.offset_from(arg) as libc::c_long as size_t),
                );
                if __errstatus != 0 as libc::c_int {
                    unreachable!();
                }
            };
        }
    } else if !(e as libc::c_uint <= LONGINT_OVERFLOW as libc::c_int as libc::c_uint
        && (0 as libc::c_int as libc::c_long) < *n_units)
    {
        strtoint_die(
            b"invalid number of chunks\0" as *const u8 as *const libc::c_char,
            arg,
        );
    }
}
unsafe fn main_0(
    mut argc: libc::c_int,
    mut argv: *mut *mut libc::c_char,
) -> libc::c_int {
    let mut split_type: Split_type = type_undef;
    let mut in_blk_size: idx_t = 0 as libc::c_int as idx_t;
    let mut page_size: idx_t = getpagesize() as idx_t;
    let mut k_units: intmax_t = 0 as libc::c_int as intmax_t;
    let mut n_units: intmax_t = 0 as libc::c_int as intmax_t;
    static mut multipliers: [libc::c_char; 15] = unsafe {
        *::core::mem::transmute::<&[u8; 15], &[libc::c_char; 15]>(b"bEGKkMmPQRTYZ0\0")
    };
    let mut c: libc::c_int = 0;
    let mut digits_optind: libc::c_int = 0 as libc::c_int;
    let mut file_size: off_t = if (0 as libc::c_int as off_t)
        < -(1 as libc::c_int) as off_t
    {
        -(1 as libc::c_int) as off_t
 