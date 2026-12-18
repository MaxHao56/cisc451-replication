pub unsafe extern "C" fn hash_do_for_each(
    mut table: *const Hash_table,
    mut processor: Hash_processor,
    mut processor_data: *mut libc::c_void,
) -> size_t {
    let mut counter: size_t = 0 as libc::c_int as size_t;
    let mut bucket: *const hash_entry = 0 as *const hash_entry;
    let mut cursor: *const hash_entry = 0 as *const hash_entry;
    bucket = (*table).bucket;
    while bucket < (*table).bucket_limit {
        if !((*bucket).data).is_null() {
            cursor = bucket;
            while !cursor.is_null() {
                if !processor
                    .expect("non-null function pointer")((*cursor).data, processor_data)
                {
                    return counter;
                }
                counter = counter.wrapping_add(1);
                counter;
                cursor = (*cursor).next;
            }
        }
        bucket = bucket.offset(1);
        bucket;
    }
    return counter;
}