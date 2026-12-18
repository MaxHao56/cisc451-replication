unsafe extern "C" fn file_name_free(mut p: *mut file_name) {
    if !p.is_null() {
        let file_name = *p;
 