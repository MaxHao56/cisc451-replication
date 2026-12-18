unsafe extern "C" fn safe_hasher(
    mut table: *const Hash_table,
    mut key: *const libc::c_void,
) -> *mut hash_entry {
    let mut n: size_t = ((*table).hasher)
        .expect("non-null function pointer")(key, (*table).n_buckets);
    if !(n < (*table).n_buckets) {
        abort();
    }
    return ((*table).bucket).offset(n as isize);
}