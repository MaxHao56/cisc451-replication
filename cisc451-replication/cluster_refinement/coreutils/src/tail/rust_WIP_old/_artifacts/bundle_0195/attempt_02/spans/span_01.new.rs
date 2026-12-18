unsafe extern "C" fn compute_bucket_size(
    mut candidate: size_t,
    mut tuning: *const Hash_tuning,
) -> size_t {
    if !(*tuning).is_n_buckets {
        let new_candidate: f32 = candidate as f32 / (*tuning).growth_threshold;
        if usize::MAX as f32 <= new_candidate {
            *__errno_location() = 12;
            return 0;
        } else {
            candidate = new_candidate as size_t;
        }
    }

    candidate = next_prime(candidate);
    if ::core::mem::size_of::<*mut hash_entry>() as usize != 0
        && (usize::MAX / ::core::mem::size_of::<*mut hash_entry>() as usize) < candidate.try_into().unwrap()
    {
        *__errno_location() = 12;
        return 0;
    }

    candidate
}
#[no_mangle]
pub unsafe extern "C" fn hash_initialize(
    candidate: size_t,
    tuning: *const Hash_tuning,
    hasher: Hash_hasher,
    comparator: Hash_comparator,
    data_freer: Hash_data_freer,
) -> *mut Hash_table {
    let mut table: *mut Hash_table = std::ptr::null_mut();
    let mut hasher = hasher;
    if hasher.is_none() {
        hasher = Some(raw_hasher);
    }
    let mut comparator = comparator;
    if comparator.is_none() {
        comparator = Some(raw_comparator);
    }

