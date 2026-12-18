unsafe extern "C" fn check_tuning(mut table: *mut Hash_table) -> bool {
    let mut tuning: *const Hash_tuning = (*table).tuning;
    let mut epsilon: libc::c_float = 0.0;
    if tuning == &default_tuning as *const Hash_tuning {
        return true;
    }
    epsilon = 0.1f32;
    if epsilon < (*tuning).growth_threshold
        && (*tuning).growth_threshold < 1.0f32 - epsilon
        && 1.0f32 + epsilon < (*tuning).growth_factor
        && 0.0f32 <= (*tuning).shrink_threshold
        && (*tuning).shrink_threshold + epsilon < (*tuning).shrink_factor
        && (*tuning).shrink_factor <= 1.0f32
        && (*tuning).shrink_threshold + epsilon < (*tuning).growth_threshold
    {
        return true;
    }
    (*table).tuning = &default_tuning;
    return false;
}