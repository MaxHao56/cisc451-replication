pub unsafe extern "C" fn hash_get_max_bucket_length(
    mut table: *const Hash_table,
) -> size_t {
    let mut bucket: *const hash_entry = 0 as *const hash_entry;
    let mut max_bucket_length: size_t = 0 as libc::c_int as size_t;
    bucket = (*table).bucket;
    while bucket < (*table).bucket_limit {
        if !((*bucket).data).is_null() {
            let mut cursor: *const hash_entry = bucket;
            let mut bucket_length: size_t = 1 as libc::c_int as size_t;
            loop {
                cursor = (*cursor).next;
                if cursor.is_null() {
                    break;
                }
                bucket_length = bucket_length.wrapping_add(1);
                bucket_length;
            }
            if bucket_length > max_bucket_length {
                max_bucket_length = bucket_length;
            }
        }
        bucket = bucket.offset(1);
        bucket;
    }
    return max_bucket_length;
}