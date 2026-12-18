pub unsafe extern "C" fn hash_reset_tuning(mut tuning: *mut Hash_tuning) {
    *tuning = default_tuning;
}