pub unsafe extern "C" fn hash_string(
    mut string: *const libc::c_char,
    mut n_buckets: size_t,
) -> size_t {
    let mut value: size_t = 0 as libc::c_int as size_t;
    let mut ch: libc::c_uchar = 0;
    loop {
        ch = *string as libc::c_uchar;
        if !(ch != 0) {
            break;
        }
        value = value
            .wrapping_mul(31 as libc::c_int as libc::c_ulong)
            .wrapping_add(ch as libc::c_ulong)
            .wrapping_rem(n_buckets);
        string = string.offset(1);
        string;
    }
    return value;
}