pub unsafe extern "C" fn hash_get_entries(
    mut table: *const Hash_table,
    mut buffer: *mut *mut libc::c_void,
    mut buffer_size: size_t,
) -> size_t {
    let mut counter: size_t = 0 as libc::c_int as size_t;
    let mut bucket: *const hash_entry = 0 as *const hash_entry;
    let mut cursor: *const hash_entry = 0 as *const hash_entry;
    bucket = (*table).bucket;
    while bucket < (*table).bucket_limit {
        if !((*bucket).data).is_null() {
            cursor = bucket;
            while !cursor.is_null() {
                if counter >= buffer_size {
                    return counter;
                }
                let fresh0 = counter;
                counter = counter.wrapping_add(1);
                let ref mut fresh1 = *buffer.offset(fresh0 as isize);
                *fresh1 = (*cursor).data;
                cursor = (*cursor).next;
            }
        }
        bucket = bucket.offset(1);
        bucket;
    }
    return counter;
}