pub unsafe extern "C" fn hash_clear(mut table: *mut Hash_table) {
    let mut bucket: *mut hash_entry = 0 as *mut hash_entry;
    bucket = (*table).bucket;
    while bucket < (*table).bucket_limit as *mut hash_entry {
        if !((*bucket).data).is_null() {
            let mut cursor: *mut hash_entry = 0 as *mut hash_entry;
            let mut next: *mut hash_entry = 0 as *mut hash_entry;
            cursor = (*bucket).next;
            while !cursor.is_null() {
                if ((*table).data_freer).is_some() {
                    ((*table).data_freer)
                        .expect("non-null function pointer")((*cursor).data);
                }
                (*cursor).data = 0 as *mut libc::c_void;
                next = (*cursor).next;
                (*cursor).next = (*table).free_entry_list;
                (*table).free_entry_list = cursor;
                cursor = next;
            }
            if ((*table).data_freer).is_some() {
                ((*table).data_freer)
                    .expect("non-null function pointer")((*bucket).data);
            }
            (*bucket).data = 0 as *mut libc::c_void;
            (*bucket).next = 0 as *mut hash_entry;
        }
        bucket = bucket.offset(1);
        bucket;
    }
    (*table).n_buckets_used = 0 as libc::c_int as size_t;
    (*table).n_entries = 0 as libc::c_int as size_t;
}