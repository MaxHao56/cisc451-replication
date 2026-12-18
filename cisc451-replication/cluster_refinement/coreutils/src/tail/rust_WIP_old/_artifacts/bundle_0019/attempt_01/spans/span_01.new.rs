unsafe extern "C" fn raw_comparator(a: *const libc::c_void, b: *const libc::c_void) -> bool {
    a == b
}
unsafe extern "C" fn check_tuning(mut table: *mut Hash_table) -> bool {
    let mut tuning: *const Hash_tuning = (*table).tuning;
 