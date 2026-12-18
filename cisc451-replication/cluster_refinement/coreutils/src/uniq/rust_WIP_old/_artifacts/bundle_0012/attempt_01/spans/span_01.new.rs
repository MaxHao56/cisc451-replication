pub unsafe extern "C" fn rpl_fclose(mut fp: *mut FILE) -> libc::c_int {
    let mut saved_errno: libc::c_int = 0;
    let mut fd: libc::c_int = 0;
    let mut result: libc::c_int = 0;
    fd = fileno(fp);
    if fd < 0 {
        return fclose(fp);
    }
    if !(__freading(fp) != 0)
        || lseek(fileno(fp), 0 as libc::c_int as __off_t, 1 as libc::c_int)
            != -(1 as libc::c_int) as libc::c_long
            && rpl_fflush(fp) != 0
    {
        saved_errno = *__errno_location();
    }
    result = fclose(fp);
    if saved_errno != 0 {
        *__errno_location() = saved_errno;
        result = -(1 as libc::c_int);
    }
 