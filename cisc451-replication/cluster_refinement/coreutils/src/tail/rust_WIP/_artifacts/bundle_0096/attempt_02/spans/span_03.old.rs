pub unsafe extern "C" fn hash_lookup(
    mut table: *const Hash_table,
    mut entry: *const libc::c_void,
) -> *mut libc::c_void {
    let mut bucket: *const hash_entry = safe_hasher(table, entry);
    let mut cursor: *const hash_entry = 0 as *const hash_entry;
    if ((*bucket).data).is_null() {
        return 0 as *mut libc::c_void;
    }
    cursor = bucket;
    while !cursor.is_null() {
        if entry == (*cursor).data as *const libc::c_void
            || ((*table).comparator)
                .expect("non-null function pointer")(entry, (*cursor).data)
                as libc::c_int != 0
        {
            return (*cursor).data;
        }
        cursor = (*cursor).next;
    }
    return 0 as *mut libc::c_void;
}