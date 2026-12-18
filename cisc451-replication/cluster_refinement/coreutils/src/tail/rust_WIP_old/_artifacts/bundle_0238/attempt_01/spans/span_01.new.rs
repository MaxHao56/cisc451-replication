unsafe extern "C" fn free_entry(mut table: *mut Hash_table, mut entry: *mut hash_entry) {
    (*entry).data = std::ptr::null_mut();
    (*entry).next = (*table).free_entry_list;
    (*table).free_entry_list = entry;
}