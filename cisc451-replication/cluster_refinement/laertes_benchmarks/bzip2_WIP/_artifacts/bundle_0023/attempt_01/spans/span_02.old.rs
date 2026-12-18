unsafe extern "C" fn showFileNames() {
    if noisy != 0 {
        fprintf(__stderrp,
                b"\tInput file = %s, output file = %s\n\x00" as *const u8 as
                    *const std::os::raw::c_char, inName.as_mut_ptr(),
                outName.as_mut_ptr());
    };
}