pub unsafe extern "C" fn hash_get_next(
    table: *const Hash_table,
    entry: *const libc::c_void,
) -> *mut libc::c_void {
    let mut bucket: *const hash_entry = safe_hasher(table, entry);
    let mut cursor: *const hash_entry = std::ptr::null();

    cursor = bucket;
    loop {
        if (*cursor).data == entry as *mut libc::c_void && !((*cursor).next).is_null() {
            return (*(*cursor).next).data;
        }
        cursor = (*cursor).next;
        if cursor.is_null() {
            break;
        }
    }

    loop {
        bucket = bucket.offset(1);
        if !(bucket < (*table).bucket_limit) {
            break;
        }
        if !((*bucket).data).is_null() {
            return (*bucket).data;
        }
 