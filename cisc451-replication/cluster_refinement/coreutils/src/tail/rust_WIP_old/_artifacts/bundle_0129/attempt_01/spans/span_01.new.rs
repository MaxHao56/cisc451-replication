pub unsafe extern "C" fn hash_get_first(
    table: *const Hash_table,
) -> *mut libc::c_void {
    let mut bucket: *const hash_entry;
    if (*table).n_entries == 0 {
        return std::ptr::null_mut();
    }
    bucket = (*table).bucket;
    loop {
        if bucket >= (*table).bucket_limit {
            abort();
        } else if !((*bucket).data).is_null() {
            return (*bucket).data;
        }
        bucket = bucket.offset(1);
    }
}
#