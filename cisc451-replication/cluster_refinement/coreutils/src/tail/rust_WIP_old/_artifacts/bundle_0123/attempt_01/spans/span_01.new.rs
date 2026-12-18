pub unsafe extern "C" fn hash_insert(
    mut table: *mut Hash_table,
    mut entry: *const libc::c_void,
) -> *mut libc::c_void {
    let mut matched_ent: *const libc::c_void = std::ptr::null();
    let mut err: libc::c_int = hash_insert_if_absent(table, entry, &mut matched_ent);
    if err == -1 {
        std::ptr::null_mut()
    } else if err == 0 {
        matched_ent as *mut libc::c_void
    } else {
 