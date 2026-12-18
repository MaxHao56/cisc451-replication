#[no_mangle]
pub unsafe extern "C" fn hash_get_n_buckets(table: *const Hash_table) -> size_t {
 