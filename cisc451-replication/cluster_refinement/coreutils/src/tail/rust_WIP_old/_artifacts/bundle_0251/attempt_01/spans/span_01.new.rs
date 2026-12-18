unsafe extern "C" fn die_pipe() {
    libc::raise(13);
    std::process::exit(1);
}