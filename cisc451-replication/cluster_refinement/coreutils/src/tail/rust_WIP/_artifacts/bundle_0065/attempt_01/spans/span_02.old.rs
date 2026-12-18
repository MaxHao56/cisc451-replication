unsafe extern "C" fn c_locale() -> locale_t {
    if c_locale_cache.is_null() {
        ::core::ptr::write_volatile(
            &mut c_locale_cache as *mut locale_t,
            newlocale(
                (1 as libc::c_int) << 0 as libc::c_int
                    | (1 as libc::c_int) << 1 as libc::c_int
                    | (1 as libc::c_int) << 2 as libc::c_int
                    | (1 as libc::c_int) << 3 as libc::c_int
                    | (1 as libc::c_int) << 4 as libc::c_int
                    | (1 as libc::c_int) << 5 as libc::c_int
                    | (1 as libc::c_int) << 7 as libc::c_int
                    | (1 as libc::c_int) << 8 as libc::c_int
                    | (1 as libc::c_int) << 9 as libc::c_int
                    | (1 as libc::c_int) << 10 as libc::c_int
                    | (1 as libc::c_int) << 11 as libc::c_int
                    | (1 as libc::c_int) << 12 as libc::c_int,
                b"C\0" as *const u8 as *const libc::c_char,
                0 as locale_t,
            ),
        );
    }
    return c_locale_cache;
}