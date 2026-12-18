pub unsafe extern "C" fn close_stdout_set_ignore_EPIPE(ignore: bool) {
    ignore_EPIPE = ignore;
}