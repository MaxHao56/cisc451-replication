pub unsafe extern "C" fn hash_get_entries(
    table: *const Hash_table,
    buffer: *mut *mut libc::c_void,
    buffer_size: size_t,
) -> size_t {
    let mut counter: size_t = 0;
    let mut bucket: *const hash_entry;
    let mut cursor: *const hash_entry;

    bucket = (*table).bucket;
    while bucket < (*table).bucket_limit {
        if !((*bucket).data).is_null() {
            cursor = bucket;
            while !cursor.is_null() {
                if counter >= buffer_size {
                    return counter;
                }
                *buffer.offset(counter as isize) = (*cursor).data;
                counter = counter.wrapping_add(1);
                cursor = (*cursor).next;
            }
        }
        bucket = bucket.offset(1);
    }
    counter
}
#[no_mangle]
p