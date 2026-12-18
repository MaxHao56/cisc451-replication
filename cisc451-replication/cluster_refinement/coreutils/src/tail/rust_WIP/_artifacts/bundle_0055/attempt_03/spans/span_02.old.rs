unsafe extern "C" fn hash_find_entry(
    mut table: *mut Hash_table,
    mut entry: *const libc::c_void,
    mut bucket_head: *mut *mut hash_entry,
    mut delete: bool,
) -> *mut libc::c_void {
    let mut bucket: *mut hash_entry = safe_hasher(table, entry);
    let mut cursor: *mut hash_entry = 0 as *mut hash_entry;
    *bucket_head = bucket;
    if ((*bucket).data).is_null() {
        return 0 as *mut libc::c_void;
    }
    if entry == (*bucket).data as *const libc::c_void
        || ((*table).comparator)
            .expect("non-null function pointer")(entry, (*bucket).data) as libc::c_int
            != 0
    {
        let mut data: *mut libc::c_void = (*bucket).data;
        if delete {
            if !((*bucket).next).is_null() {
                let mut next: *mut hash_entry = (*bucket).next;
                *bucket = *next;
                free_entry(table, next);
            } else {
                (*bucket).data = 0 as *mut libc::c_void;
            }
        }
        return data;
    }
    cursor = bucket;
    while !((*cursor).next).is_null() {
        if entry == (*(*cursor).next).data as *const libc::c_void
            || ((*table).comparator)
                .expect("non-null function pointer")(entry, (*(*cursor).next).data)
                as libc::c_int != 0
        {
            let mut data_0: *mut libc::c_void = (*(*cursor).next).data;
            if delete {
                let mut next_0: *mut hash_entry = (*cursor).next;
                (*cursor).next = (*next_0).next;
                free_entry(table, next_0);
            }
            return data_0;
        }
        cursor = (*cursor).next;
    }
    return 0 as *mut libc::c_void;
}