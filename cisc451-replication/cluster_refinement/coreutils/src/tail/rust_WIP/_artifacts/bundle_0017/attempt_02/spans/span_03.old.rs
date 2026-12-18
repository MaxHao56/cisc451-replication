pub unsafe extern "C" fn hash_get_n_buckets_used(
    mut table: *const Hash_table,
) -> size_t {
    return (*table).n_buckets_used;
}