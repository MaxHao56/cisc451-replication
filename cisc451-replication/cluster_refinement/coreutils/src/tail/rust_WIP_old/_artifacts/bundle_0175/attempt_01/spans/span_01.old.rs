pub unsafe extern "C" fn hash_get_n_entries(mut table: *const Hash_table) -> size_t {
    return (*table).n_entries;
}