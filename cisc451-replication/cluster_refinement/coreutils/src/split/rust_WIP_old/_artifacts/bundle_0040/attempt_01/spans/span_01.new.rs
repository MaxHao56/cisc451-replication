unsafe extern "C" fn run_static_initializers() {
    have_dupfd_cloexec = if false {
        -1
    } else {
        0
    };
}