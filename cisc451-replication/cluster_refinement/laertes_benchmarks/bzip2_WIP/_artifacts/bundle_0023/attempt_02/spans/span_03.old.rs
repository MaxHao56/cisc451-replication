unsafe extern "C" fn panic(mut s: *const Char) -> ! {
    fprintf(__stderrp,
            b"\n%s: PANIC -- internal consistency error:\n\t%s\n\tThis is a BUG.  Please report it to:\n\tbzip2-devel@sourceware.org\n\x00"
                as *const u8 as *const std::os::raw::c_char, progName, s);
    showFileNames();
    cleanUpAndFail(3 as std::os::raw::c_int);
}