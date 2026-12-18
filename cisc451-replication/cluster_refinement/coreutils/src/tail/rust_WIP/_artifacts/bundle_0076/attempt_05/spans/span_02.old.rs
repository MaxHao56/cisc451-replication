unsafe extern "C" fn compute_bucket_size(
    mut candidate: size_t,
    mut tuning: *const Hash_tuning,
) -> size_t {
    let mut current_block: u64;
    if !(*tuning).is_n_buckets {
        let mut new_candidate: libc::c_float = candidate as libc::c_float
            / (*tuning).growth_threshold;
        if 18446744073709551615 as libc::c_ulong as libc::c_float <= new_candidate {
            current_block = 8933918830699217881;
        } else {
            candidate = new_candidate as size_t;
            current_block = 12675440807659640239;
        }
    } else {
        current_block = 12675440807659640239;
    }
    match current_block {
        12675440807659640239 => {
            candidate = next_prime(candidate);
            if !(::core::mem::size_of::<*mut hash_entry>() as libc::c_ulong
                != 0 as libc::c_int as libc::c_ulong
                && (if (9223372036854775807 as libc::c_long as libc::c_ulong)
                    < 18446744073709551615 as libc::c_ulong
                {
                    9223372036854775807 as libc::c_long as libc::c_ulong
                } else {
                    (18446744073709551615 as libc::c_ulong)
                        .wrapping_sub(1 as libc::c_int as libc::c_ulong)
                })
                    .wrapping_div(
                        ::core::mem::size_of::<*mut hash_entry>() as libc::c_ulong,
                    ) < candidate)
            {
                return candidate;
            }
        }
        _ => {}
    }
    *__errno_location() = 12 as libc::c_int;
    return 0 as libc::c_int as size_t;
}