unsafe extern "C" fn tail(
    filename: *const libc::c_char,
    fd: libc::c_int,
    n_units: uintmax_t,
    read_pos: *mut uintmax_t,
) -> bool {
    *read_pos = 0 as libc::c_int as uintmax_t;
    if count_lines {
        tail_lines(filename, fd, n_units, read_pos)
    } else {
        tail_bytes(filename, fd, n_units, read_pos)
    }
}