pub unsafe extern "C" fn hash_table_ok(mut table: *const Hash_table) -> bool {
    let mut bucket: *const hash_entry = 0 as *const hash_entry;
    let mut n_buckets_used: size_t = 0 as libc::c_int as size_t;
    let mut n_entries: size_t = 0 as libc::c_int as size_t;
    bucket = (*table).bucket;
    while bucket < (*table).bucket_limit {
        if !((*bucket).data).is_null() {
            let mut cursor: *const hash_entry = bucket;
            n_buckets_used = n_buckets_used.wrapping_add(1);
            n_buckets_used;
            n_entries = n_entries.wrapping_add(1);
            n_entries;
            loop {
                cursor = (*cursor).next;
                if cursor.is_null() {
                    break;
                }
                n_entries = n_entries.wrapping_add(1);
                n_entries;
            }
        }
        bucket = bucket.offset(1);
        bucket;
    }
    if n_buckets_used == (*table).n_buckets_used && n_entries == (*table).n_entries {
        return 1 as libc::c_int != 0;
    }
    return 0 as libc::c_int != 0;
}