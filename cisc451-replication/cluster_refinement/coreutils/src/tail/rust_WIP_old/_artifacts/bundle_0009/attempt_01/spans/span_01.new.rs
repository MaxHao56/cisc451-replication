unsafe extern "C" fn raw_hasher(data: *const libc::c_void, n: size_t) -> size_t {
    let val: size_t = rotr_sz(data as size_t, 3);
    val % n
}