pub unsafe extern "C" fn hash_insert_if_absent(
    mut table: *mut Hash_table,
    mut entry: *const libc::c_void,
    mut matched_ent: *mut *const libc::c_void,
) -> libc::c_int {
    let mut data: *mut libc::c_void = 0 as *mut libc::c_void;
    let mut bucket: *mut hash_entry = 0 as *mut hash_entry;
    if entry.is_null() {
        abort();
    }
    data = hash_find_entry(table, entry, &mut bucket, 0 as libc::c_int != 0);
    if !data.is_null() {
        if !matched_ent.is_null() {
            *matched_ent = data;
        }
        return 0 as libc::c_int;
    }
    if (*table).n_buckets_used as libc::c_float
        > (*(*table).tuning).growth_threshold * (*table).n_buckets as libc::c_float
    {
        check_tuning(table);
        if (*table).n_buckets_used as libc::c_float
            > (*(*table).tuning).growth_threshold * (*table).n_buckets as libc::c_float
        {
            let mut tuning: *const Hash_tuning = (*table).tuning;
            let mut candidate: libc::c_float = if (*tuning).is_n_buckets as libc::c_int
                != 0
            {
                (*table).n_buckets as libc::c_float * (*tuning).growth_factor
            } else {
                (*table).n_buckets as libc::c_float * (*tuning).growth_factor
                    * (*tuning).growth_threshold
            };
            if 18446744073709551615 as libc::c_ulong as libc::c_float <= candidate {
                *__errno_location() = 12 as libc::c_int;
                return -(1 as libc::c_int);
            }
            if !hash_rehash(table, candidate as size_t) {
                return -(1 as libc::c_int);
            }
            if !(hash_find_entry(table, entry, &mut bucket, 0 as libc::c_int != 0))
                .is_null()
            {
                abort();
            }
        }
    }
    if !((*bucket).data).is_null() {
        let mut new_entry: *mut hash_entry = allocate_entry(table);
        if new_entry.is_null() {
            return -(1 as libc::c_int);
        }
        (*new_entry).data = entry as *mut libc::c_void;
        (*new_entry).next = (*bucket).next;
        (*bucket).next = new_entry;
        (*table).n_entries = ((*table).n_entries).wrapping_add(1);
        (*table).n_entries;
        return 1 as libc::c_int;
    }
    (*bucket).data = entry as *mut libc::c_void;
    (*table).n_entries = ((*table).n_entries).wrapping_add(1);
    (*table).n_entries;
    (*table).n_buckets_used = ((*table).n_buckets_used).wrapping_add(1);
    (*table).n_buckets_used;
    return 1 as libc::c_int;
}