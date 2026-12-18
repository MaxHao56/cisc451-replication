unsafe extern "C" fn setExit(mut v: Int32) {
    if v > exitValue { exitValue = v };
}