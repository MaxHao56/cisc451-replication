pub unsafe extern "C" fn rpl_fseeko(
    mut fp: *mut FILE,
    mut offset: off_t,
    mut whence: libc::c_int,
) -> libc::c_int {
    if (*fp)._IO_read_end == (*fp)._IO_read_ptr
        && (*fp)._IO_write_ptr == (*fp)._IO_write_base && ((*fp)._IO_save_base).is_null()
    {
        let mut pos: off_t = lseek(fileno(fp), offset, whence);
        if pos == -(1 as libc::c_int) as libc::c_long {
            return -(1 as libc::c_int);
        }
        (*fp)._flags &= !(0x10 as libc::c_int);
        (*fp)._offset = pos;
        return 0 as libc::c_int;
    }
    return fseeko(fp, offset, whence);
}