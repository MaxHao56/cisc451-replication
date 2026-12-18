unsafe extern "C" fn allocate_entry(mut table: *mut Hash_table) -> *mut hash_entry {
    let mut new: *mut hash_entry = std::ptr::null_mut();
    if !((*table).free_entry_list).is_null() {
        new = (*table).free_entry_list;
        (*table).free_entry_list = (*new).next;
    } else {
        new = malloc(std::mem::size_of::<hash_entry>() as libc::c_ulong) as *mut hash_entry;
    }
    new
}
u