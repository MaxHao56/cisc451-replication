unsafe extern "C" fn is_prime(candidate: usize) -> bool {
    let mut divisor: usize = 3;
    let mut square: usize = divisor.wrapping_mul(divisor);
    while square <= candidate {
        if candidate.wrapping_rem(divisor) == 0 {
            return false;
        }
        divisor = divisor.wrapping_add(2);
        square = divisor.wrapping_mul(divisor);
    }
    true
}
unsafe extern "C" fn next_prime(mut candidate: size_t) -> size_t {
    if candidate < 10 as libc::c_int as libc::c_ulong {
        candidate = 10 as libc::c_int as size_t;
    }
    candidate |= 1 as libc::c_int as libc::c_ulong;
 