unsafe extern "C" fn tailable_stdin(
    f: *const File_spec,
    n_files: size_t,
) -> bool {
    let mut i: size_t = 0;
    while i < n_files {
        if !(*f.offset(i as isize)).ignore
            && strcmp(
                (*f.offset(i as isize)).name,
                b"-\0" as *const u8 as *const libc::c_char,
            ) == 0
        {
            return true;
        }
        i = i.wrapping_add(1);
    }
    false
}
u