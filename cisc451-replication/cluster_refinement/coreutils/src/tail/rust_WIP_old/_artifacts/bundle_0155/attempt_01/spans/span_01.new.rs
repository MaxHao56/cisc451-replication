unsafe extern "C" fn ignore_fifo_and_pipe(
    mut f: *mut File_spec,
    mut n_files: size_t,
) -> size_t {
    let mut n_viable: size_t = 0;
    let mut i: size_t = 0;
    while i < n_files {
        let file_spec = &mut *f.offset(i as isize);
        let is_a_fifo_or_pipe: bool = strcmp(
            file_spec.name,
            b"-\0" as *const u8 as *const libc::c_char,
        ) == 0
            && !file_spec.ignore
            && 0 <= file_spec.fd
            && (file_spec.mode & 0o170000 == 0o10000
                || false
                    && isapipe(file_spec.fd) != 0);
        if is_a_fifo_or_pipe {
            file_spec.fd = -1;
            file_spec.ignore = true;
        } else {
            n_viable = n_viable.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    return n_viable;
}
u