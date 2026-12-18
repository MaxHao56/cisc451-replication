pub fn hash_reset_tuning(tuning: &mut Hash_tuning) {
    unsafe { *tuning = default_tuning; }
}