pub unsafe extern "C" fn genann_free(mut ann: *mut genann) {
    /* The weight, output, and delta pointers go to the same buffer. */
    free(ann as *mut std::os::raw::c_void);
}