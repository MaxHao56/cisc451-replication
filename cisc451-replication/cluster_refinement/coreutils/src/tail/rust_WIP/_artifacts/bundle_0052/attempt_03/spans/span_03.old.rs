pub unsafe extern "C" fn hash_insert(
    mut table: *mut Hash_table,
    mut entry: *const libc::c_void,
) -> *mut libc::c_void {
    let mut matched_ent: *const libc::c_void = 0 as *const libc::c_void;
    let mut err: libc::c_int = hash_insert_if_absent(table, entry, &mut matched_ent);
    return if err == -(1 as libc::c_int) {
        0 as *mut libc::c_void
    } else {
        (if err == 0 as libc::c_int { matched_ent } else { entry }) as *mut libc::c_void
    };
}