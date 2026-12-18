unsafe extern "C" fn valid_file_spec(f: *const File_spec) -> bool {
    ((*f).fd == -1) ^ ((*f).errnum == 0)
}
u