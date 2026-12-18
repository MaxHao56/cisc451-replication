pub unsafe extern "C" fn hash_free(mut table: *mut Hash_table) {
    let mut bucket: *mut hash_entry = 0 as *mut hash_entry;
    let mut cursor: *mut hash_entry = 0 as *mut hash_entry;
    let mut next: *mut hash_entry = 0 as *mut hash_entry;
    let mut err: libc::c_int = *__errno_location();
    if ((*table).data_freer).is_some() && (*table).n_entries != 0 {
        bucket = (*table).bucket;
        while bucket < (*table).bucket_limit as *mut hash_entry {
            if !((*bucket).data).is_null() {
                cursor = bucket;
                while !cursor.is_null() {
                    ((*table).data_freer)
                        .expect("non-null function pointer")((*cursor).data);
                    cursor = (*cursor).next;
                }
            }
            bucket = bucket.offset(1);
            bucket;
        }
    }
    bucket = (*table).bucket;
    while bucket < (*table).bucket_limit as *mut hash_entry {
        cursor = (*bucket).next;
        while !cursor.is_null() {
            next = (*cursor).next;
            free(cursor as *mut libc::c_void);
            cursor = next;
        }
        bucket = bucket.offset(1);
        bucket;
    }
    cursor = (*table).free_entry_list;
    while !cursor.is_null() {
        next = (*cursor).next;
        free(cursor as *mut libc::c_void);
        cursor = next;
    }
    free((*table).bucket as *mut libc::c_void);
    free(table as *mut libc::c_void);
    *__errno_location() = err;
}