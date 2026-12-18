pub fn rpl_fseeko(mut fp: *mut FILE, offset: off_t, whence: libc::c_int) -> libc::c_int {
    unsafe {
        if (*fp)._IO_read_end == (*fp)._IO_read_ptr
            && (*fp)._IO_write_ptr == (*fp)._IO_write_base
            && ((*fp)._IO_save_base).is_null()
        {
            let fd = fileno(fp);
            let pos = lseek(fd, offset, whence);
            if pos == -1 {
                return -1;
            }
            (*fp)._flags &= !(0x10 as libc::c_int);
            (*fp)._offset = pos;
            return 0;
        }
        fseeko(fp, offset, whence)
    }
}