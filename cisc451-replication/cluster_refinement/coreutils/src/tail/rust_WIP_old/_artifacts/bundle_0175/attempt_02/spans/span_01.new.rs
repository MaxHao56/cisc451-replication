pub unsafe extern "C" fn hash_get_n_entries(table: *const Hash_table) -> size_t {
    (*table).n_entries
}