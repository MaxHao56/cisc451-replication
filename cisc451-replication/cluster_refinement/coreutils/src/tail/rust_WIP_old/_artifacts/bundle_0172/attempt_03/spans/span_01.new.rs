pub unsafe extern "C" fn hash_get_max_bucket_length(
    table: *const Hash_table,
) -> size_t {
    let mut max_bucket_length: size_t = 0;
    let mut bucket = (*table).bucket as *mut hash_entry;
    let bucket_limit = (*table).bucket_limit as *mut hash_entry;
    while bucket < bucket_limit {
        if !((*bucket).data).is_null() {
            let mut cursor = bucket;
            let mut bucket_length: size_t = 1;
            loop {
                cursor = (*cursor).next;
                if cursor.is_null() {
                    break;
                }
                bucket_length = bucket_length.wrapping_add(1);
            }
            if bucket_length > max_bucket_length {
                max_bucket_length = bucket_length;
            }
        }
        bucket = bucket.offset(1);
    }
    max_bucket_length
}
#[no_mangle]
p