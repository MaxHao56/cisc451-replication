pub unsafe fn hash_get_n_buckets_used(table: *const Hash_table) -> size_t {
    (*table).n_buckets_used
}
#[no_mangle]
p