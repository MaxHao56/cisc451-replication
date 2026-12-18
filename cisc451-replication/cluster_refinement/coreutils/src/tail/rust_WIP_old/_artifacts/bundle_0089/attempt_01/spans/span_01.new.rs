unsafe extern "C" fn is_prime(candidate: usize) -> bool {
    let mut divisor: usize = 3;
    let mut square: usize = divisor.wrapping_mul(divisor);
    while square < candidate && candidate.wrapping_rem(divisor) != 0 {
        divisor = divisor.wrapping_add(1);
        square = square.wrapping_add(4usize.wrapping_mul(divisor));
        divisor = divisor.wrapping_add(1);
    }
    candidate.wrapping_rem(divisor) != 0
}
unsafe extern "C" fn next_prime(mut candidate: size_t) -> size_t {
    if candidate < 10 as libc::c_int as libc::c_ulong {
        candidate = 10 as libc::c_int as size_t;
    }
    candidate |= 1 as libc::c_int as libc::c_ulong;
    while 18446744073709551615 as libc::c_ulong != candidate && !is_prime(candidate) {
        candidate = (candidate as libc::c_ulong)
 