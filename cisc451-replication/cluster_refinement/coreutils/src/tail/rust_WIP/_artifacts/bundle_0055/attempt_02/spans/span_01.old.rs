unsafe extern "C" fn free_entry(mut table: *mut Hash_table, mut entry: *mut hash_entry) {
    (*entry).data = 0 as *mut libc::c_void;
    (*entry).next = (*table).free_entry_list;
    (*table).free_entry_list = entry;
}