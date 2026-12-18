pub unsafe extern "C" fn hash_get_n_entries(table: *const Hash_table) -> usize {
    (*table).n_entries
}