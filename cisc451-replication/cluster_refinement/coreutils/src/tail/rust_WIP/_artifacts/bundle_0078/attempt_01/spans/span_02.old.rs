pub unsafe extern "C" fn hash_rehash(
    mut table: *mut Hash_table,
    mut candidate: size_t,
) -> bool {
    let mut storage: Hash_table = Hash_table {
        bucket: 0 as *mut hash_entry,
        bucket_limit: 0 as *const hash_entry,
        n_buckets: 0,
        n_buckets_used: 0,
        n_entries: 0,
        tuning: 0 as *const Hash_tuning,
        hasher: None,
        comparator: None,
        data_freer: None,
        free_entry_list: 0 as *mut hash_entry,
    };
    let mut new_table: *mut Hash_table = 0 as *mut Hash_table;
    let mut new_size: size_t = compute_bucket_size(candidate, (*table).tuning);
    if new_size == 0 {
        return 0 as libc::c_int != 0;
    }
    if new_size == (*table).n_buckets {
        return 1 as libc::c_int != 0;
    }
    new_table = &mut storage;
    (*new_table)
        .bucket = calloc(new_size, ::core::mem::size_of::<hash_entry>() as libc::c_ulong)
        as *mut hash_entry;
    if ((*new_table).bucket).is_null() {
        return 0 as libc::c_int != 0;
    }
    (*new_table).n_buckets = new_size;
    (*new_table).bucket_limit = ((*new_table).bucket).offset(new_size as isize);
    (*new_table).n_buckets_used = 0 as libc::c_int as size_t;
    (*new_table).n_entries = 0 as libc::c_int as size_t;
    (*new_table).tuning = (*table).tuning;
    (*new_table).hasher = (*table).hasher;
    (*new_table).comparator = (*table).comparator;
    (*new_table).data_freer = (*table).data_freer;
    (*new_table).free_entry_list = (*table).free_entry_list;
    if transfer_entries(new_table, table, 0 as libc::c_int != 0) {
        free((*table).bucket as *mut libc::c_void);
        (*table).bucket = (*new_table).bucket;
        (*table).bucket_limit = (*new_table).bucket_limit;
        (*table).n_buckets = (*new_table).n_buckets;
        (*table).n_buckets_used = (*new_table).n_buckets_used;
        (*table).free_entry_list = (*new_table).free_entry_list;
        return 1 as libc::c_int != 0;
    }
    let mut err: libc::c_int = *__errno_location();
    (*table).free_entry_list = (*new_table).free_entry_list;
    if !(transfer_entries(table, new_table, 1 as libc::c_int != 0) as libc::c_int != 0
        && transfer_entries(table, new_table, 0 as libc::c_int != 0) as libc::c_int != 0)
    {
        abort();
    }
    free((*new_table).bucket as *mut libc::c_void);
    *__errno_location() = err;
    return 0 as libc::c_int != 0;
}