unsafe extern "C" fn valid_file_spec(mut f: *const File_spec) -> bool {
    return ((*f).fd == -(1 as libc::c_int)) as libc::c_int
        ^ ((*f).errnum == 0 as libc::c_int) as libc::c_int != 0;
}