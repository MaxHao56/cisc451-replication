pub unsafe extern "C" fn fadvise(mut fp: *mut FILE, mut advice: fadvice_t) {
    if !fp.is_null() {
        fdadvise(
            fileno(fp),
            0 as libc::c_int as off_t,
            0 as libc::c_int as off_t,
            advice,
        );
    }
}