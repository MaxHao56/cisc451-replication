pub unsafe extern "C" fn hash_get_first(
    mut table: *const Hash_table,
) -> *mut libc::c_void {
    let mut bucket: *const hash_entry = 0 as *const hash_entry;
    if (*table).n_entries == 0 as libc::c_int as libc::c_ulong {
        return 0 as *mut libc::c_void;
    }
    bucket = (*table).bucket;
    loop {
        if !(bucket < (*table).bucket_limit) {
            abort();
        } else if !((*bucket).data).is_null() {
            return (*bucket).data
        }
        bucket = bucket.offset(1);
        bucket;
    };
}