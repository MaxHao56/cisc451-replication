pub unsafe extern "C" fn check_output(mut info: *const ti_indicator_info,
                                      mut size: std::os::raw::c_int,
                                      mut inputs:
                                          *const *const std::os::raw::c_double,
                                      mut options: *const std::os::raw::c_double,
                                      mut outputs:
                                          *const *mut std::os::raw::c_double) {
    let mut s: std::os::raw::c_int = 0;
    s = (*info).start.expect("non-null function pointer")(options);
    let mut o: std::os::raw::c_int = 0;
    o = 0 as std::os::raw::c_int;
    while o < (*info).outputs {
        let mut max: std::os::raw::c_double = 0 as std::os::raw::c_int as std::os::raw::c_double;
        let mut min: std::os::raw::c_double = 0 as std::os::raw::c_int as std::os::raw::c_double;
        let mut i: std::os::raw::c_int = 0;
        i = 0 as std::os::raw::c_int;
        while i < size - s {
            let op: std::os::raw::c_double =
                *(*outputs.offset(o as isize)).offset(i as isize);
            let in_0: std::os::raw::c_double =
                *(*inputs.offset(0 as std::os::raw::c_int as
                                     isize)).offset((i + s) as isize);
            max = if in_0 > max { in_0 } else { max };
            min = if in_0 < min { in_0 } else { min };
            match (*info).type_0 {
                1 => {
                    if op > max * 1.5f64 + 2 as std::os::raw::c_int as std::os::raw::c_double
                           ||
                           op <
                               min * 0.5f64 -
                                   2 as std::os::raw::c_int as std::os::raw::c_double {
                        let mut k: std::os::raw::c_int = 0;
                        let mut j: std::os::raw::c_int = 0;
                        printf(b"\nInputs:\x00" as *const u8 as
                                   *const std::os::raw::c_char);
                        k = 0 as std::os::raw::c_int;
                        while k < size {
                            printf(b" %f\x00" as *const u8 as
                                       *const std::os::raw::c_char,
                                   *(*inputs.offset(0 as std::os::raw::c_int as
                                                        isize)).offset(k as
                                                                           isize));
                            k += 1
                        }
                        printf(b"\nOptions:\x00" as *const u8 as
                                   *const std::os::raw::c_char);
                        k = 0 as std::os::raw::c_int;
                        while k < (*info).options {
                            printf(b" %f\x00" as *const u8 as
                                       *const std::os::raw::c_char,
                                   *options.offset(k as isize));
                            k += 1
                        }
                        j = 0 as std::os::raw::c_int;
                        while j < (*info).outputs {
                            printf(b"\nOutput[%d]:\x00" as *const u8 as
                                       *const std::os::raw::c_char, j);
                            k = 0 as std::os::raw::c_int;
                            while k < size {
                                printf(b" %f\x00" as *const u8 as
                                           *const std::os::raw::c_char,
                                       *(*outputs.offset(j as
                                                             isize)).offset(k
                                                                                as
                                                                                isize));
                                k += 1
                            }
                            j += 1
                        }
                        printf(b"\nERROR Output is out of range for input: input: %f output: %f\n\x00"
                                   as *const u8 as *const std::os::raw::c_char, in_0,
                               op);
                        if (0 as std::os::raw::c_int == 0) as std::os::raw::c_int as
                               std::os::raw::c_long != 0 {
                            __assert_rtn((*::std::mem::transmute::<&[u8; 13],
                                                                   &[std::os::raw::c_char; 13]>(b"check_output\x00")).as_ptr(),
                                         b"fuzzer.c\x00" as *const u8 as
                                             *const std::os::raw::c_char,
                                         94 as std::os::raw::c_int,
                                         b"0\x00" as *const u8 as
                                             *const std::os::raw::c_char);
                        } else { };
                    }
                }
                _ => { }
            }
            i += 1
        }
        o += 1
    };
}