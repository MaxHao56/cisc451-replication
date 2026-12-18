unsafe extern "C" fn raw_hasher(mut data: *const libc::c_void, mut n: size_t) -> size_t {
    let mut val: size_t = rotr_sz(data as size_t, 3 as libc::c_int);
    return val.wrapping_rem(n);
}