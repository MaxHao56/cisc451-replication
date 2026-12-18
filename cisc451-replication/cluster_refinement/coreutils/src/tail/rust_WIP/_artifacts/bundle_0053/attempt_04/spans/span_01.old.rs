unsafe extern "C" fn check_tuning(mut table: *mut Hash_table) -> bool {
    let mut tuning: *const Hash_tuning = (*table).tuning;
    let mut epsilon: libc::c_float = 0.;
    if tuning == &default_tuning as *const Hash_tuning {
        return 1 as libc::c_int != 0;
    }
    epsilon = 0.1f32;
    if epsilon < (*tuning).growth_threshold
        && (*tuning).growth_threshold < 1 as libc::c_int as libc::c_float - epsilon
        && 1 as libc::c_int as libc::c_float + epsilon < (*tuning).growth_factor
        && 0 as libc::c_int as libc::c_float <= (*tuning).shrink_threshold
        && (*tuning).shrink_threshold + epsilon < (*tuning).shrink_factor
        && (*tuning).shrink_factor <= 1 as libc::c_int as libc::c_float
        && (*tuning).shrink_threshold + epsilon < (*tuning).growth_threshold
    {
        return 1 as libc::c_int != 0;
    }
    (*table).tuning = &default_tuning;
    return 0 as libc::c_int != 0;
}