pub unsafe extern "C" fn test_ind_name(mut fp: *mut FILE,
                                       mut name: *const std::os::raw::c_char,
                                       mut count: std::os::raw::c_int) {
    /*Find indicator from name.*/
    let mut info: *const ti_indicator_info = ti_find_indicator(name);
    if info.is_null() {
        printf(b"Couldn\'t find indicator %s\n\x00" as *const u8 as
                   *const std::os::raw::c_char, name);
        ltests += 1;
        if 0 as std::os::raw::c_int == 0 {
            lfails += 1;
            printf(b"%s:%d error \n\x00" as *const u8 as *const std::os::raw::c_char,
                   b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
                   99 as std::os::raw::c_int);
        }
        return
    }
    let ind_num: std::os::raw::c_int =
        info.offset_from(ti_indicators.as_mut_ptr()) as std::os::raw::c_long
            as std::os::raw::c_int;
    if count != 0 { tested[ind_num as usize] = 1 as std::os::raw::c_int }
    let mut options: [std::os::raw::c_double; 10] = [0.; 10];
    let mut o: *mut std::os::raw::c_double = options.as_mut_ptr();
    let mut s: *const std::os::raw::c_char = 0 as *const std::os::raw::c_char;
    loop  {
        s =
            strtok(0 as *mut std::os::raw::c_char,
                   b" \n\r\x00" as *const u8 as *const std::os::raw::c_char);
        if s.is_null() { break ; }
        *o = atof(s);
        o = o.offset(1)
    }
    ltests += 1;
    if o.offset_from(options.as_mut_ptr()) as std::os::raw::c_long as
           std::os::raw::c_int != (*info).options {
        lfails += 1;
        printf(b"%s:%d (%d != %d)\n\x00" as *const u8 as *const std::os::raw::c_char,
               b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
               117 as std::os::raw::c_int,
               o.offset_from(options.as_mut_ptr()) as std::os::raw::c_long as
                   std::os::raw::c_int, (*info).options);
    }
    let mut i: std::os::raw::c_int = 0;
    let mut inputs: [*mut std::os::raw::c_double; 10] =
        [0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double,
         0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double,
         0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double,
         0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double,
         0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double];
    let mut answers: [*mut std::os::raw::c_double; 10] =
        [0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double,
         0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double,
         0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double,
         0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double,
         0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double];
    let mut outputs: [*mut std::os::raw::c_double; 10] =
        [0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double,
         0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double,
         0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double,
         0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double,
         0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double];
    let mut input_size: std::os::raw::c_int = 0 as std::os::raw::c_int;
    i = 0 as std::os::raw::c_int;
    while i < (*info).inputs {
        inputs[i as usize] =
            malloc((::std::mem::size_of::<std::os::raw::c_double>() as
                        std::os::raw::c_ulong).wrapping_mul(512 as std::os::raw::c_int as
                                                        std::os::raw::c_ulong)) as
                *mut std::os::raw::c_double;
        input_size = get_array(fp, inputs[i as usize]);
        i += 1
    }
    let mut answer_size: std::os::raw::c_int = 0 as std::os::raw::c_int;
    i = 0 as std::os::raw::c_int;
    while i < (*info).outputs {
        answers[i as usize] =
            malloc((::std::mem::size_of::<std::os::raw::c_double>() as
                        std::os::raw::c_ulong).wrapping_mul(512 as std::os::raw::c_int as
                                                        std::os::raw::c_ulong)) as
                *mut std::os::raw::c_double;
        outputs[i as usize] =
            malloc((::std::mem::size_of::<std::os::raw::c_double>() as
                        std::os::raw::c_ulong).wrapping_mul(512 as std::os::raw::c_int as
                                                        std::os::raw::c_ulong)) as
                *mut std::os::raw::c_double;
        answer_size = get_array(fp, answers[i as usize]);
        i += 1
    }
    let ret: std::os::raw::c_int =
        (*info).indicator.expect("non-null function pointer")(input_size,
                                                              inputs.as_mut_ptr()
                                                                  as
                                                                  *const *const std::os::raw::c_double,
                                                              options.as_mut_ptr(),
                                                              outputs.as_mut_ptr());
    ltests += 1;
    if !(ret == 0 as std::os::raw::c_int) {
        lfails += 1;
        printf(b"%s:%d error \n\x00" as *const u8 as *const std::os::raw::c_char,
               b"smoke.c\x00" as *const u8 as *const std::os::raw::c_char,
               139 as std::os::raw::c_int);
    }
    let mut output_size: std::os::raw::c_int =
        input_size -
            (*info).start.expect("non-null function pointer")(options.as_mut_ptr());
    if output_size < 0 as std::os::raw::c_int { output_size = 0 as std::os::raw::c_int }
    i = 0 as std::os::raw::c_int;
    while i < (*info).outputs {
        compare_arrays(answers[i as usize], outputs[i as usize], answer_size,
                       output_size);
        i += 1
    }
    i = 0 as std::os::raw::c_int;
    while i < (*info).inputs {
        free(inputs[i as usize] as *mut std::os::raw::c_void);
        i += 1
    }
    i = 0 as std::os::raw::c_int;
    while i < (*info).outputs {
        free(answers[i as usize] as *mut std::os::raw::c_void);
        i += 1
    }
    i = 0 as std::os::raw::c_int;
    while i < (*info).outputs {
        free(outputs[i as usize] as *mut std::os::raw::c_void);
        i += 1
    };
}