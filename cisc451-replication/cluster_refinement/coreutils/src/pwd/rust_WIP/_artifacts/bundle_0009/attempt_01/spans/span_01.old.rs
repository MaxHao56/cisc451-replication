pub unsafe extern "C" fn close_stdout_set_file_name(mut file: *const libc::c_char) {
    file_name = file;
}