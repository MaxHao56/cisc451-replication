unsafe extern "C" fn transfer_entries(
    mut dst: *mut Hash_table,
    mut src: *mut Hash_table,
    mut safe: bool,
) -> bool {
    let mut bucket: *mut hash_entry = std::ptr::null_mut();
    let mut cursor: *mut hash_entry = std::ptr::null_mut();
    let mut next: *mut hash_entry = std::ptr::null_mut();
    bucket = (*src).bucket;
    while bucket < (*src).bucket_limit as *mut hash_entry {
        if !((*bucket).data).is_null() {
            let mut data: *mut libc::c_void = std::ptr::null_mut();
            let mut new_bucket: *mut hash_entry = std::ptr::null_mut();
            cursor = (*bucket).next;
            while !cursor.is_null() {
                data = (*cursor).data;
                new_bucket = safe_hasher(dst, data);
                next = (*cursor).next;
                if !((*new_bucket).data).is_null() {
                    (*cursor).next = (*new_bucket).next;
                    (*new_bucket).next = cursor;
                } else {
                    (*new_bucket).data = data;
                    (*dst).n_buckets_used = ((*dst).n_buckets_used).wrapping_add(1);
                    (*dst).n_buckets_used;
                    free_entry(dst, cursor);
                }
                cursor = next;
            }
            data = (*bucket).data;
            (*bucket).next = std::ptr::null_mut();
            if !safe {
                new_bucket = safe_hasher(dst, data);
                if !((*new_bucket).data).is_null() {
                    let mut new_entry: *mut hash_entry = allocate_entry(dst);
                    if new_entry.is_null() {
                        return false;
                    }
                    (*new_entry).data = data;
                    (*new_entry).next = (*new_bucket).next;
                    (*new_bucket).next = new_entry;
                } else {
                    (*new_bucket).data = data;
                    (*dst).n_buckets_used = ((*dst).n_buckets_used).wrapping_add(1);
                    (*dst).n_buckets_used;
                }
                (*bucket).data = std::ptr::null_mut();
                (*src).n_buckets_used = ((*src).n_buckets_used).wrapping_sub(1);
                (*src).n_buckets_used;
            }
        }
        bucket = bucket.offset(1);
    }
    return true;
}
#