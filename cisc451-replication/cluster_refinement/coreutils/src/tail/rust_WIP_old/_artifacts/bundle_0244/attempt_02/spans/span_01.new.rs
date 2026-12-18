unsafe extern "C" fn check_output_alive() {
    if !monitor_output {
        return;
    }
    if iopoll(-1, 1, false) == -2 {
        die_pipe();
    }
}
unsafe extern "C" fn valid_file_spec(f: *const File_spec) -> bool {
 