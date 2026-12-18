pub fn hash_string(string: *const libc::c_char, n_buckets: usize) -> usize {
    let mut value: usize = 0;
    let mut string_ptr = string;

    unsafe {
        while *string_ptr != 0 {
            let ch = *string_ptr as libc::c_uchar;
            value = value
                .wrapping_mul(31)
                .wrapping_add(ch as usize)
                .wrapping_rem(n_buckets);
            string_ptr = string_ptr.offset(1);
        }
    }
    value
}
unsafe extern "C" fn is_prime(mut candidate: size_t) -> bool {
    let mut divisor: size_t = 3 as libc::c_int as size_t;
    let mut square: size_t = divisor.wrapping_mul(divisor);
 