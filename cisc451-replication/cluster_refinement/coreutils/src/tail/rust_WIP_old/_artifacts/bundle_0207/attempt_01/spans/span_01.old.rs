unsafe extern "C" fn tail(
    mut filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_units: uintmax_t,
    mut read_pos: *mut uintmax_t,
) -> bool {
    *read_pos = 0 as libc::c_int as uintmax_t;
    if count_lines {
        return tail_lines(filename, fd, n_units, read_pos)
    } else {
        return tail_bytes(filename, fd, n_units, read_pos)
    };
}