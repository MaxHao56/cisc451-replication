pub unsafe extern "C" fn hash_remove(
    mut table: *mut Hash_table,
    mut entry: *const libc::c_void,
) -> *mut libc::c_void {
    let mut data: *mut libc::c_void = 0 as *mut libc::c_void;
    let mut bucket: *mut hash_entry = 0 as *mut hash_entry;
    data = hash_find_entry(table, entry, &mut bucket, 1 as libc::c_int != 0);
    if data.is_null() {
        return 0 as *mut libc::c_void;
    }
    (*table).n_entries = ((*table).n_entries).wrapping_sub(1);
    (*table).n_entries;
    if ((*bucket).data).is_null() {
        (*table).n_buckets_used = ((*table).n_buckets_used).wrapping_sub(1);
        (*table).n_buckets_used;
        if ((*table).n_buckets_used as libc::c_float)
            < (*(*table).tuning).shrink_threshold * (*table).n_buckets as libc::c_float
        {
            check_tuning(table);
            if ((*table).n_buckets_used as libc::c_float)
                < (*(*table).tuning).shrink_threshold
                    * (*table).n_buckets as libc::c_float
            {
                let mut tuning: *const Hash_tuning = (*table).tuning;
                let mut candidate: size_t = (if (*tuning).is_n_buckets as libc::c_int
                    != 0
                {
                    (*table).n_buckets as libc::c_float * (*tuning).shrink_factor
                } else {
                    (*table).n_buckets as libc::c_float * (*tuning).shrink_factor
                        * (*tuning).growth_threshold
                }) as size_t;
                if !hash_rehash(table, candidate) {
                    let mut cursor: *mut hash_entry = (*table).free_entry_list;
                    let mut next: *mut hash_entry = 0 as *mut hash_entry;
                    while !cursor.is_null() {
                        next = (*cursor).next;
                        free(cursor as *mut libc::c_void);
                        cursor = next;
                    }
                    (*table).free_entry_list = 0 as *mut hash_entry;
                }
            }
        }
    }
    return data;
}