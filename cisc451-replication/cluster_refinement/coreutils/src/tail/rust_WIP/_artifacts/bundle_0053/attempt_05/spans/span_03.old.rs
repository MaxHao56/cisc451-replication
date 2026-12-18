pub unsafe extern "C" fn hash_delete(
    mut table: *mut Hash_table,
    mut entry: *const libc::c_void,
) -> *mut libc::c_void {
    return hash_remove(table, entry);
}