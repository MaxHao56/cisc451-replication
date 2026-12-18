pub unsafe extern "C" fn hash_initialize(
    candidate: size_t,
    tuning: *const Hash_tuning,
    hasher: Hash_hasher,
    comparator: Hash_comparator,
    data_freer: Hash_data_freer,
) -> *mut Hash_table {
    let mut table: *mut Hash_table = std::ptr::null_mut();
    let mut hasher = hasher;
    if hasher.is_none() {
        hasher = Some(raw_hasher);
    }
    let mut comparator = comparator;
    if comparator.is_none() {
        comparator = Some(raw_comparator);
    }

    table = malloc(std::mem::size_of::<Hash_table>() as libc::c_ulong) as *mut Hash_table;
    if table.is_null() {
        return std::ptr::null_mut();
    }

    let mut tuning = tuning;
    if tuning.is_null() {
        tuning = &default_tuning;
    }

    (*table).tuning = tuning;

    if !check_tuning(table) {
        *__errno_location() = 22;
    } else {
        (*table).n_buckets = compute_bucket_size(candidate, tuning);
        if (*table).n_buckets != 0 {
            (*table).bucket = calloc(
                (*table).n_buckets,
                std::mem::size_of::<hash_entry>() as libc::c_ulong,
            ) as *mut hash_entry;

            if !((*table).bucket).is_null() {
                (*table).bucket_limit = (*table).bucket.offset((*table).n_buckets as isize);
                (*table).n_buckets_used = 0;
                (*table).n_entries = 0;
                (*table).hasher = hasher;
                (*table).comparator = comparator;
                (*table).data_freer = data_freer;
                (*table).free_entry_list = std::ptr::null_mut();
                return table;
            }
        }
    }

    free(table as *mut libc::c_void);
    std::ptr::null_mut()
}