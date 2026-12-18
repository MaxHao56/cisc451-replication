unsafe extern "C" fn any_remote_file(
    f: *const File_spec,
    n_files: size_t,
) -> bool {
    for i in 0..n_files {
        if (*f.offset(i as isize)).fd >= 0 && (*f.offset(i as isize)).remote {
            return true;
        }
    }
    false
}
unsafe extern "C" fn any_non_remote_file(
    f: *const File_spec,
    n_files: size_t,
) -> bool {
 