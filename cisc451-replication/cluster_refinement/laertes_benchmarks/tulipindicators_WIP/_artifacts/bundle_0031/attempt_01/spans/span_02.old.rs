pub unsafe extern "C" fn test_buffer() {
    let mut b: *mut ti_buffer = ti_buffer_new(3 as std::os::raw::c_int);
    if (*b).pushes >= (*b).size {
        (*b).sum -= *(*b).vals.as_mut_ptr().offset((*b).index as isize)
    }
    (*b).sum += 5.0f64;
    *(*b).vals.as_mut_ptr().offset((*b).index as isize) = 5.0f64;
    (*b).pushes += 1 as std::os::raw::c_int;
    (*b).index = (*b).index + 1 as std::os::raw::c_int;
    if (*b).index >= (*b).size { (*b).index = 0 as std::os::raw::c_int }
    ltests += 1;
    if fabs((*b).sum - 5.0f64) > 0.001f64 {
        lfails += 1;
        printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
               b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
               190 as std::os::raw::c_int, (*b).sum, 5.0f64);
    }
    if (*b).pushes >= (*b).size {
        (*b).sum -= *(*b).vals.as_mut_ptr().offset((*b).index as isize)
    }
    (*b).sum += 5.0f64;
    *(*b).vals.as_mut_ptr().offset((*b).index as isize) = 5.0f64;
    (*b).pushes += 1 as std::os::raw::c_int;
    (*b).index = (*b).index + 1 as std::os::raw::c_int;
    if (*b).index >= (*b).size { (*b).index = 0 as std::os::raw::c_int }
    ltests += 1;
    if fabs((*b).sum - 10.0f64) > 0.001f64 {
        lfails += 1;
        printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
               b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
               191 as std::os::raw::c_int, (*b).sum, 10.0f64);
    }
    if (*b).pushes >= (*b).size {
        (*b).sum -= *(*b).vals.as_mut_ptr().offset((*b).index as isize)
    }
    (*b).sum += 1.0f64;
    *(*b).vals.as_mut_ptr().offset((*b).index as isize) = 1.0f64;
    (*b).pushes += 1 as std::os::raw::c_int;
    (*b).index = (*b).index + 1 as std::os::raw::c_int;
    if (*b).index >= (*b).size { (*b).index = 0 as std::os::raw::c_int }
    ltests += 1;
    if fabs((*b).sum - 11.0f64) > 0.001f64 {
        lfails += 1;
        printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
               b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
               192 as std::os::raw::c_int, (*b).sum, 11.0f64);
    }
    if (*b).pushes >= (*b).size {
        (*b).sum -= *(*b).vals.as_mut_ptr().offset((*b).index as isize)
    }
    (*b).sum += 1.0f64;
    *(*b).vals.as_mut_ptr().offset((*b).index as isize) = 1.0f64;
    (*b).pushes += 1 as std::os::raw::c_int;
    (*b).index = (*b).index + 1 as std::os::raw::c_int;
    if (*b).index >= (*b).size { (*b).index = 0 as std::os::raw::c_int }
    ltests += 1;
    if fabs((*b).sum - 7.0f64) > 0.001f64 {
        lfails += 1;
        printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
               b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
               193 as std::os::raw::c_int, (*b).sum, 7.0f64);
    }
    if (*b).pushes >= (*b).size {
        (*b).sum -= *(*b).vals.as_mut_ptr().offset((*b).index as isize)
    }
    (*b).sum += 3.0f64;
    *(*b).vals.as_mut_ptr().offset((*b).index as isize) = 3.0f64;
    (*b).pushes += 1 as std::os::raw::c_int;
    (*b).index = (*b).index + 1 as std::os::raw::c_int;
    if (*b).index >= (*b).size { (*b).index = 0 as std::os::raw::c_int }
    ltests += 1;
    if fabs((*b).sum - 5.0f64) > 0.001f64 {
        lfails += 1;
        printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
               b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
               194 as std::os::raw::c_int, (*b).sum, 5.0f64);
    }
    if (*b).pushes >= (*b).size {
        (*b).sum -= *(*b).vals.as_mut_ptr().offset((*b).index as isize)
    }
    (*b).sum += 1.0f64;
    *(*b).vals.as_mut_ptr().offset((*b).index as isize) = 1.0f64;
    (*b).pushes += 1 as std::os::raw::c_int;
    (*b).index = (*b).index + 1 as std::os::raw::c_int;
    if (*b).index >= (*b).size { (*b).index = 0 as std::os::raw::c_int }
    ltests += 1;
    if fabs((*b).sum - 5.0f64) > 0.001f64 {
        lfails += 1;
        printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
               b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
               195 as std::os::raw::c_int, (*b).sum, 5.0f64);
    }
    if (*b).pushes >= (*b).size {
        (*b).sum -= *(*b).vals.as_mut_ptr().offset((*b).index as isize)
    }
    (*b).sum += 2.0f64;
    *(*b).vals.as_mut_ptr().offset((*b).index as isize) = 2.0f64;
    (*b).pushes += 1 as std::os::raw::c_int;
    (*b).index = (*b).index + 1 as std::os::raw::c_int;
    if (*b).index >= (*b).size { (*b).index = 0 as std::os::raw::c_int }
    ltests += 1;
    if fabs((*b).sum - 6.0f64) > 0.001f64 {
        lfails += 1;
        printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
               b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
               196 as std::os::raw::c_int, (*b).sum, 6.0f64);
    }
    if (*b).pushes >= (*b).size {
        (*b).sum -= *(*b).vals.as_mut_ptr().offset((*b).index as isize)
    }
    (*b).sum += 3.0f64;
    *(*b).vals.as_mut_ptr().offset((*b).index as isize) = 3.0f64;
    (*b).pushes += 1 as std::os::raw::c_int;
    (*b).index = (*b).index + 1 as std::os::raw::c_int;
    if (*b).index >= (*b).size { (*b).index = 0 as std::os::raw::c_int }
    ltests += 1;
    if fabs((*b).sum - 6.0f64) > 0.001f64 {
        lfails += 1;
        printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
               b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
               197 as std::os::raw::c_int, (*b).sum, 6.0f64);
    }
    ltests += 1;
    if fabs(*(*b).vals.as_mut_ptr().offset((((*b).index + (*b).size -
                                                 1 as std::os::raw::c_int +
                                                 0 as std::os::raw::c_int) %
                                                (*b).size) as isize) - 3.0f64)
           > 0.001f64 {
        lfails += 1;
        printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
               b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
               199 as std::os::raw::c_int,
               *(*b).vals.as_mut_ptr().offset((((*b).index + (*b).size -
                                                    1 as std::os::raw::c_int +
                                                    0 as std::os::raw::c_int) %
                                                   (*b).size) as isize),
               3.0f64);
    }
    ltests += 1;
    if fabs(*(*b).vals.as_mut_ptr().offset((((*b).index + (*b).size -
                                                 1 as std::os::raw::c_int +
                                                 -(1 as std::os::raw::c_int)) %
                                                (*b).size) as isize) - 2.0f64)
           > 0.001f64 {
        lfails += 1;
        printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
               b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
               200 as std::os::raw::c_int,
               *(*b).vals.as_mut_ptr().offset((((*b).index + (*b).size -
                                                    1 as std::os::raw::c_int +
                                                    -(1 as std::os::raw::c_int)) %
                                                   (*b).size) as isize),
               2.0f64);
    }
    ltests += 1;
    if fabs(*(*b).vals.as_mut_ptr().offset((((*b).index + (*b).size -
                                                 1 as std::os::raw::c_int +
                                                 -(2 as std::os::raw::c_int)) %
                                                (*b).size) as isize) - 1.0f64)
           > 0.001f64 {
        lfails += 1;
        printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
               b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
               201 as std::os::raw::c_int,
               *(*b).vals.as_mut_ptr().offset((((*b).index + (*b).size -
                                                    1 as std::os::raw::c_int +
                                                    -(2 as std::os::raw::c_int)) %
                                                   (*b).size) as isize),
               1.0f64);
    }
    ltests += 1;
    if fabs(*(*b).vals.as_mut_ptr().offset((((*b).index + (*b).size -
                                                 1 as std::os::raw::c_int +
                                                 -(3 as std::os::raw::c_int)) %
                                                (*b).size) as isize) - 3.0f64)
           > 0.001f64 {
        lfails += 1;
        printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
               b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
               202 as std::os::raw::c_int,
               *(*b).vals.as_mut_ptr().offset((((*b).index + (*b).size -
                                                    1 as std::os::raw::c_int +
                                                    -(3 as std::os::raw::c_int)) %
                                                   (*b).size) as isize),
               3.0f64);
    }
    ti_buffer_free(b);
}