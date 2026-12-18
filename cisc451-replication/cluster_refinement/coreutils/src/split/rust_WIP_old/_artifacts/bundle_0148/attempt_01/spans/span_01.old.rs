unsafe extern "C" fn clear_ungetc_buffer_preserving_position(mut fp: *mut FILE) {
    if (*fp)._flags & 0x100 as libc::c_int != 0 {
        rpl_fseeko(fp, 0 as libc::c_int as off_t, 1 as libc::c_int);
    }
}