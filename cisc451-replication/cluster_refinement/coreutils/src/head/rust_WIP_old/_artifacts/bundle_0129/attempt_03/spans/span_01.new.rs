unsafe extern "C" fn elide_tail_lines_file(
    mut filename: *const libc::c_char,
    mut fd: libc::c_int,
    mut n_elide: uintmax_t,
    mut st: *const stat,
    mut current_pos: off_t,
) -> bool {
    let mut size: off_t = (*st).st_size;
    if presume_input_pipe != 0
        || current_pos < 0
        || size
            <= (if (0) < (*st).st_blksize
                && (*st).st_blksize as libc::c_ulong
                    <= (usize::MAX
                        .wrapping_div((8 as libc::c_int as libc::c_ulong).try_into().unwrap())
                        .wrapping_add((1 as libc::c_int as libc::c_ulong).try_into().unwrap())) as i64
            {
                (*st).st_blksize as i64
            } else {
                512 as i64
            })
    {
        return elide_tail_lines_pipe(filename, fd, n_elide, current_pos);
    } else {
        return size <= current_pos
            || elide_tail_lines_seekable(filename, fd, n_elide, current_pos, size) != 0;
    };
}
u