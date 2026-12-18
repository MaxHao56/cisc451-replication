unsafe extern "C" fn bsClose(mut bs: *mut BitStream) {
    let mut retVal: Int32 = 0;
    if (*bs).mode as std::os::raw::c_int == 'w' as i32 {
        while (*bs).buffLive < 8 as std::os::raw::c_int {
            (*bs).buffLive += 1;
            (*bs).buffer <<= 1 as std::os::raw::c_int
        }
        retVal = putc((*bs).buffer as UChar as std::os::raw::c_int, (*bs).handle);
        if retVal == -(1 as std::os::raw::c_int) { writeError(); }
        bytesOut = bytesOut.wrapping_add(1);
        retVal = fflush((*bs).handle);
        if retVal == -(1 as std::os::raw::c_int) { writeError(); }
    }
    retVal = fclose((*bs).handle);
    if retVal == -(1 as std::os::raw::c_int) {
        if (*bs).mode as std::os::raw::c_int == 'w' as i32 {
            writeError();
        } else { readError(); }
    }
    free(bs as *mut std::os::raw::c_void);
}