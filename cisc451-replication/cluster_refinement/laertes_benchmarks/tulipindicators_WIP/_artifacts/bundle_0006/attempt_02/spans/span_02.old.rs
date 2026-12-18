pub unsafe extern "C" fn stress(mut info: *const ti_indicator_info) {
    let opt_count: std::os::raw::c_int = (*info).options;
    printf(b"%s (%s) (%d options)\n\x00" as *const u8 as *const std::os::raw::c_char,
           (*info).name, (*info).full_name, opt_count);
    let mut inputs: [*const std::os::raw::c_double; 10] =
        [0 as *const std::os::raw::c_double, 0 as *const std::os::raw::c_double,
         0 as *const std::os::raw::c_double, 0 as *const std::os::raw::c_double,
         0 as *const std::os::raw::c_double, 0 as *const std::os::raw::c_double,
         0 as *const std::os::raw::c_double, 0 as *const std::os::raw::c_double,
         0 as *const std::os::raw::c_double, 0 as *const std::os::raw::c_double];
    let mut inputs0: [*const std::os::raw::c_double; 10] =
        [0 as *const std::os::raw::c_double, 0 as *const std::os::raw::c_double,
         0 as *const std::os::raw::c_double, 0 as *const std::os::raw::c_double,
         0 as *const std::os::raw::c_double, 0 as *const std::os::raw::c_double,
         0 as *const std::os::raw::c_double, 0 as *const std::os::raw::c_double,
         0 as *const std::os::raw::c_double, 0 as *const std::os::raw::c_double];
    let mut outputs: [*mut std::os::raw::c_double; 10] =
        [0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double,
         0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double,
         0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double,
         0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double,
         0 as *mut std::os::raw::c_double, 0 as *mut std::os::raw::c_double];
    let mut i: std::os::raw::c_int = 0;
    i = 0 as std::os::raw::c_int;
    while i < 10 as std::os::raw::c_int {
        inputs[i as usize] =
            if i < (*info).inputs {
                dummy_in.as_mut_ptr()
            } else { 0 as *mut std::os::raw::c_double };
        inputs0[i as usize] =
            if i < (*info).inputs {
                dummy_in0.as_mut_ptr()
            } else { 0 as *mut std::os::raw::c_double };
        outputs[i as usize] =
            if i < (*info).outputs {
                dummy_ot.as_mut_ptr()
            } else { 0 as *mut std::os::raw::c_double };
        i += 1
    }
    let mut options_index: [std::os::raw::c_int; 11] =
        [0 as std::os::raw::c_int, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let mut options: [std::os::raw::c_double; 10] = [0.; 10];
    let mut choices: std::os::raw::c_int =
        (::std::mem::size_of::<[std::os::raw::c_double; 29]>() as
             std::os::raw::c_ulong).wrapping_div(::std::mem::size_of::<std::os::raw::c_double>()
                                             as std::os::raw::c_ulong) as std::os::raw::c_int;
    let mut size: std::os::raw::c_int =
        (::std::mem::size_of::<[std::os::raw::c_double; 20]>() as
             std::os::raw::c_ulong).wrapping_div(::std::mem::size_of::<std::os::raw::c_double>()
                                             as std::os::raw::c_ulong) as std::os::raw::c_int;
    let mut j: std::os::raw::c_int = 0;
    let mut count: std::os::raw::c_int = 0 as std::os::raw::c_int;
    loop  {
        count += 1;
        j = 0 as std::os::raw::c_int;
        while j < opt_count {
            options[j as usize] =
                optionsd[options_index[j as usize] as usize];
            printf(b" %f\x00" as *const u8 as *const std::os::raw::c_char,
                   options[j as usize]);
            j += 1
        }
        let mut r: std::os::raw::c_int = 0;
        printf(b" 0\x00" as *const u8 as *const std::os::raw::c_char);
        r =
            (*info).indicator.expect("non-null function pointer")(0 as
                                                                      std::os::raw::c_int,
                                                                  inputs.as_mut_ptr(),
                                                                  options.as_mut_ptr(),
                                                                  outputs.as_mut_ptr());
        if r == 0 as std::os::raw::c_int {
            check_output(info, 0 as std::os::raw::c_int, inputs.as_mut_ptr(),
                         options.as_mut_ptr(), outputs.as_mut_ptr());
        }
        printf(b" 1\x00" as *const u8 as *const std::os::raw::c_char);
        r =
            (*info).indicator.expect("non-null function pointer")(1 as
                                                                      std::os::raw::c_int,
                                                                  inputs.as_mut_ptr(),
                                                                  options.as_mut_ptr(),
                                                                  outputs.as_mut_ptr());
        if r == 0 as std::os::raw::c_int {
            check_output(info, 1 as std::os::raw::c_int, inputs.as_mut_ptr(),
                         options.as_mut_ptr(), outputs.as_mut_ptr());
        }
        printf(b" 2\x00" as *const u8 as *const std::os::raw::c_char);
        r =
            (*info).indicator.expect("non-null function pointer")(2 as
                                                                      std::os::raw::c_int,
                                                                  inputs.as_mut_ptr(),
                                                                  options.as_mut_ptr(),
                                                                  outputs.as_mut_ptr());
        if r == 0 as std::os::raw::c_int {
            check_output(info, 2 as std::os::raw::c_int, inputs.as_mut_ptr(),
                         options.as_mut_ptr(), outputs.as_mut_ptr());
        }
        printf(b" 3\x00" as *const u8 as *const std::os::raw::c_char);
        r =
            (*info).indicator.expect("non-null function pointer")(3 as
                                                                      std::os::raw::c_int,
                                                                  inputs.as_mut_ptr(),
                                                                  options.as_mut_ptr(),
                                                                  outputs.as_mut_ptr());
        if r == 0 as std::os::raw::c_int {
            check_output(info, 3 as std::os::raw::c_int, inputs.as_mut_ptr(),
                         options.as_mut_ptr(), outputs.as_mut_ptr());
        }
        printf(b" %d\x00" as *const u8 as *const std::os::raw::c_char, size);
        r =
            (*info).indicator.expect("non-null function pointer")(size,
                                                                  inputs.as_mut_ptr(),
                                                                  options.as_mut_ptr(),
                                                                  outputs.as_mut_ptr());
        if r == 0 as std::os::raw::c_int {
            check_output(info, size, inputs.as_mut_ptr(),
                         options.as_mut_ptr(), outputs.as_mut_ptr());
        }
        printf(b" 0s\x00" as *const u8 as *const std::os::raw::c_char);
        r =
            (*info).indicator.expect("non-null function pointer")(size,
                                                                  inputs0.as_mut_ptr(),
                                                                  options.as_mut_ptr(),
                                                                  outputs.as_mut_ptr());
        if r == 0 as std::os::raw::c_int {
            check_output(info, size, inputs0.as_mut_ptr(),
                         options.as_mut_ptr(), outputs.as_mut_ptr());
        }
        printf(b"\r                                                  \r\x00"
                   as *const u8 as *const std::os::raw::c_char);
        j = 0 as std::os::raw::c_int;
        loop  {
            options_index[j as usize] =
                (options_index[j as usize] + 1 as std::os::raw::c_int) % choices;
            let fresh0 = j;
            j = j + 1;
            if !(options_index[fresh0 as usize] == 0 as std::os::raw::c_int) {
                break ;
            }
        }
        if !(j <= opt_count) { break ; }
    }
    if !(0.1f64 >
             fabs(count as std::os::raw::c_double -
                      pow(choices as std::os::raw::c_double,
                          opt_count as std::os::raw::c_double))) as std::os::raw::c_int as
           std::os::raw::c_long != 0 {
        __assert_rtn((*::std::mem::transmute::<&[u8; 7],
                                               &[std::os::raw::c_char; 7]>(b"stress\x00")).as_ptr(),
                     b"fuzzer.c\x00" as *const u8 as *const std::os::raw::c_char,
                     154 as std::os::raw::c_int,
                     b".1 > fabs(count - (pow(choices, opt_count)))\x00" as
                         *const u8 as *const std::os::raw::c_char);
    } else { };
}