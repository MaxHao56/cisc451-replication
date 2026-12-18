unsafe extern "C" fn writeError() {
    fprintf(__stderrp,
            b"%s: I/O error reading `%s\', possible reason follows.\n\x00" as
                *const u8 as *const std::os::raw::c_char, progName.as_mut_ptr(),
            inFileName.as_mut_ptr());
    perror(progName.as_mut_ptr());
    fprintf(__stderrp,
            b"%s: warning: output file(s) may be incomplete.\n\x00" as
                *const u8 as *const std::os::raw::c_char, progName.as_mut_ptr());
    exit(1 as std::os::raw::c_int);
}