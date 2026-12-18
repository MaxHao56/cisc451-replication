pub unsafe extern "C" fn hash_initialize(
    mut candidate: size_t,
    mut tuning: *const Hash_tuning,
    mut hasher: Hash_hasher,
    mut comparator: Hash_comparator,
    mut data_freer: Hash_data_freer,
) -> *mut Hash_table {
    let mut table: *mut Hash_table = 0 as *mut Hash_table;
    if hasher.is_none() {
        hasher = Some(
            raw_hasher as unsafe extern "C" fn(*const libc::c_void, size_t) -> size_t,
        );
    }
    if comparator.is_none() {
        comparator = Some(
            raw_comparator
                as unsafe extern "C" fn(*const libc::c_void, *const libc::c_void) -> bool,
        );
    }
    table = malloc(::core::mem::size_of::<Hash_table>() as libc::c_ulong)
        as *mut Hash_table;
    if table.is_null() {
        return 0 as *mut Hash_table;
    }
    if tuning.is_null() {
        tuning = &default_tuning;
    }
    (*table).tuning = tuning;
    if !check_tuning(table) {
        *__errno_location() = 22 as libc::c_int;
    } else {
        (*table).n_buckets = compute_bucket_size(candidate, tuning);
        if !((*table).n_buckets == 0) {
            (*table)
                .bucket = calloc(
                (*table).n_buckets,
                ::core::mem::size_of::<hash_entry>() as libc::c_ulong,
            ) as *mut hash_entry;
            if !((*table).bucket).is_null() {
                (*table)
                    .bucket_limit = ((*table).bucket)
                    .offset((*table).n_buckets as isize);
                (*table).n_buckets_used = 0 as libc::c_int as size_t;
                (*table).n_entries = 0 as libc::c_int as size_t;
                (*table).hasher = hasher;
                (*table).comparator = comparator;
                (*table).data_freer = data_freer;
                (*table).free_entry_list = 0 as *mut hash_entry;
                return table;
            }
        }
    }
    free(table as *mut libc::c_void);
    return 0 as *mut Hash_table;
}