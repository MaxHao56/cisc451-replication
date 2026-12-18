pub unsafe extern "C" fn hash_get_next(
    mut table: *const Hash_table,
    mut entry: *const libc::c_void,
) -> *mut libc::c_void {
    let mut bucket: *const hash_entry = safe_hasher(table, entry);
    let mut cursor: *const hash_entry = 0 as *const hash_entry;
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
    }
    return 0 as *mut libc::c_void;
}