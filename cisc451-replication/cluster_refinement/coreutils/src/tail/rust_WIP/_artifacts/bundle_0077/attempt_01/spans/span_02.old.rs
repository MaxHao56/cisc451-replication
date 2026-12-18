unsafe extern "C" fn is_prime(mut candidate: size_t) -> bool {
    let mut divisor: size_t = 3 as libc::c_int as size_t;
    let mut square: size_t = divisor.wrapping_mul(divisor);
    while square < candidate && candidate.wrapping_rem(divisor) != 0 {
        divisor = divisor.wrapping_add(1);
        divisor;
        square = (square as libc::c_ulong)
            .wrapping_add((4 as libc::c_int as libc::c_ulong).wrapping_mul(divisor))
            as size_t as size_t;
        divisor = divisor.wrapping_add(1);
        divisor;
    }
    return if candidate.wrapping_rem(divisor) != 0 {
        1 as libc::c_int
    } else {
        0 as libc::c_int
    } != 0;
}