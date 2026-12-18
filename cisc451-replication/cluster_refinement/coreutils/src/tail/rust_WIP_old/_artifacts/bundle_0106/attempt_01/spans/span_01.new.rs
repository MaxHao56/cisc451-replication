pub unsafe extern "C" fn hash_table_ok(table: *const Hash_table) -> bool {
    let mut bucket: *const hash_entry = std::ptr::null();
    let mut n_buckets_used: size_t = 0;
    let mut n_entries: size_t = 0;
    bucket = (*table).bucket;
    while bucket < (*table).bucket_limit {
        if !((*bucket).data).is_null() {
            let mut cursor: *const hash_entry = bucket;
            n_buckets_used = n_buckets_used.wrapping_add(1);
            n_entries = n_entries.wrapping_add(1);
            loop {
                cursor = (*cursor).next;
                if cursor.is_null() {
                    break;
                }
                n_entries = n_entries.wrapping_add(1);
            }
        }
        bucket = bucket.offset(1);
    }
    if n_buckets_used == (*table).n_buckets_used && n_entries == (*table).n_entries {
        return true;
    }
    return false;
}
#[no_mangle]
pub unsafe extern "C" fn hash_print_statistics(
    table: *const Hash_table,
 