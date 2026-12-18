pub unsafe extern "C" fn BZ2_bzclose(mut b: *mut std::os::raw::c_void) {
    let mut bzerr: std::os::raw::c_int = 0;
    let mut fp: *mut FILE = 0 as *mut FILE;
    if b.is_null() { return }
    fp = (*(b as *mut bzFile)).handle;
    if (*(b as *mut bzFile)).writing != 0 {
        BZ2_bzWriteClose(&mut bzerr, b, 0 as std::os::raw::c_int,
                         0 as *mut std::os::raw::c_uint, 0 as *mut std::os::raw::c_uint);
        if bzerr != 0 as std::os::raw::c_int {
            BZ2_bzWriteClose(0 as *mut std::os::raw::c_int, b, 1 as std::os::raw::c_int,
                             0 as *mut std::os::raw::c_uint, 0 as *mut std::os::raw::c_uint);
        }
    } else { BZ2_bzReadClose(&mut bzerr, b); }
    if fp != __stdinp && fp != __stdoutp { fclose(fp); };
}