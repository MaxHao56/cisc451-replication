unsafe extern "C" fn next_prime(mut candidate: size_t) -> size_t {
    if candidate < 10 as libc::c_int as libc::c_ulong {
        candidate = 10 as libc::c_int as size_t;
    }
    candidate |= 1 as libc::c_int as libc::c_ulong;
    while 18446744073709551615 as libc::c_ulong != candidate && !is_prime(candidate) {
        candidate = (candidate as libc::c_ulong)
            .wrapping_add(2 as libc::c_int as libc::c_ulong) as size_t as size_t;
    }
    return candidate;
}