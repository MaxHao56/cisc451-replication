pub unsafe extern "C" fn hash_print_statistics(
    mut table: *const Hash_table,
    mut stream: *mut FILE,
) {
    let mut n_entries: size_t = hash_get_n_entries(table);
    let mut n_buckets: size_t = hash_get_n_buckets(table);
    let mut n_buckets_used: size_t = hash_get_n_buckets_used(table);
    let mut max_bucket_length: size_t = hash_get_max_bucket_length(table);
    fprintf(
        stream,
        b"# entries:         %lu\n\0" as *const u8 as *const libc::c_char,
        n_entries,
    );
    fprintf(
        stream,
        b"# buckets:         %lu\n\0" as *const u8 as *const libc::c_char,
        n_buckets,
    );
    fprintf(
        stream,
        b"# buckets used:    %lu (%.2f%%)\n\0" as *const u8 as *const libc::c_char,
        n_buckets_used,
        100.0f64 * n_buckets_used as libc::c_double / n_buckets as libc::c_double,
    );
    fprintf(
        stream,
        b"max bucket length: %lu\n\0" as *const u8 as *const libc::c_char,
        max_bucket_length,
    );
}