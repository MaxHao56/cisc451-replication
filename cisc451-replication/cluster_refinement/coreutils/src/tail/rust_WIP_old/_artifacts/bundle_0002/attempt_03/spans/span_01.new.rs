pub unsafe extern "C" fn hash_lookup(
    table: *const Hash_table,
    entry: *const libc::c_void,
) -> *mut libc::c_void {
    let bucket: *const hash_entry = safe_hasher(table, entry);
    let mut cursor: *const hash_entry = std::ptr::null();
    if (*bucket).data.is_null() {
        return std::ptr::null_mut();
    }
    cursor = bucket;
    while !cursor.is_null() {
        if entry == (*cursor).data as *const libc::c_void
            || ((*table).comparator)
                .expect("non-null function pointer")(entry, (*cursor).data) as libc::c_int != 0
        {
            return (*cursor).data;
        }
        cursor = (*cursor).next;
    }
    std::ptr::null_mut()
}
#