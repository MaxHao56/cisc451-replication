unsafe extern "C" fn safe_hasher(
    table: *const Hash_table,
    key: *const libc::c_void,
) -> *mut hash_entry {
    let table_ref = &*table;
    let n: size_t = (table_ref.hasher)
        .expect("non-null function pointer")(key, table_ref.n_buckets);
    if !(n < table_ref.n_buckets) {
        abort();
    }
 