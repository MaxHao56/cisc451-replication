unsafe fn main_0(mut argc: std::os::raw::c_int, mut argv: *mut *mut std::os::raw::c_char)
 -> std::os::raw::c_int {
    let mut info: *const ti_indicator_info = ti_indicators.as_mut_ptr();
    if argc < 2 as std::os::raw::c_int {
        printf(b"No indicator given.\n\x00" as *const u8 as
                   *const std::os::raw::c_char);
        printf(b"Example:\n\x00" as *const u8 as *const std::os::raw::c_char);
        printf(b"\tsample ma 5\x00" as *const u8 as *const std::os::raw::c_char);
        return 1 as std::os::raw::c_int
    }
    if strcmp(*argv.offset(1 as std::os::raw::c_int as isize),
              b"--version\x00" as *const u8 as *const std::os::raw::c_char) ==
           0 as std::os::raw::c_int {
        printf(b"TI VERSION: %s, TI BUILD: %d\n\x00" as *const u8 as
                   *const std::os::raw::c_char,
               b"0.8.4\x00" as *const u8 as *const std::os::raw::c_char,
               1537377628 as std::os::raw::c_int);
        return 0 as std::os::raw::c_int
    }
    if strcmp(*argv.offset(1 as std::os::raw::c_int as isize),
              b"--list\x00" as *const u8 as *const std::os::raw::c_char) ==
           0 as std::os::raw::c_int {
        loop  {
            if (*info).type_0 == 1 as std::os::raw::c_int {
                printf(b"type overlay \x00" as *const u8 as
                           *const std::os::raw::c_char);
            } else if (*info).type_0 == 2 as std::os::raw::c_int {
                printf(b"type indicator \x00" as *const u8 as
                           *const std::os::raw::c_char);
            } else if (*info).type_0 == 3 as std::os::raw::c_int {
                printf(b"type math \x00" as *const u8 as *const std::os::raw::c_char);
            } else if (*info).type_0 == 4 as std::os::raw::c_int {
                printf(b"type simple \x00" as *const u8 as
                           *const std::os::raw::c_char);
            } else {
                printf(b"type unknown \x00" as *const u8 as
                           *const std::os::raw::c_char);
            }
            printf(b"name %s \x00" as *const u8 as *const std::os::raw::c_char,
                   (*info).name);
            printf(b"full_name {%s} \x00" as *const u8 as *const std::os::raw::c_char,
                   (*info).full_name);
            let mut i: std::os::raw::c_int = 0;
            printf(b"inputs {\x00" as *const u8 as *const std::os::raw::c_char);
            i = 0 as std::os::raw::c_int;
            while i < (*info).inputs {
                printf(b"%s%s\x00" as *const u8 as *const std::os::raw::c_char,
                       if i != 0 {
                           b" \x00" as *const u8 as *const std::os::raw::c_char
                       } else { b"\x00" as *const u8 as *const std::os::raw::c_char },
                       (*info).input_names[i as usize]);
                i += 1
            }
            printf(b"} \x00" as *const u8 as *const std::os::raw::c_char);
            printf(b"options {\x00" as *const u8 as *const std::os::raw::c_char);
            i = 0 as std::os::raw::c_int;
            while i < (*info).options {
                printf(b"%s{%s}\x00" as *const u8 as *const std::os::raw::c_char,
                       if i != 0 {
                           b" \x00" as *const u8 as *const std::os::raw::c_char
                       } else { b"\x00" as *const u8 as *const std::os::raw::c_char },
                       (*info).option_names[i as usize]);
                i += 1
            }
            printf(b"} \x00" as *const u8 as *const std::os::raw::c_char);
            printf(b"outputs {\x00" as *const u8 as *const std::os::raw::c_char);
            i = 0 as std::os::raw::c_int;
            while i < (*info).outputs {
                printf(b"%s{%s}\x00" as *const u8 as *const std::os::raw::c_char,
                       if i != 0 {
                           b" \x00" as *const u8 as *const std::os::raw::c_char
                       } else { b"\x00" as *const u8 as *const std::os::raw::c_char },
                       (*info).output_names[i as usize]);
                i += 1
            }
            printf(b"}\x00" as *const u8 as *const std::os::raw::c_char);
            printf(b"\n\x00" as *const u8 as *const std::os::raw::c_char);
            info = info.offset(1);
            if (*info).name.is_null() { break ; }
        }
        return 0 as std::os::raw::c_int
    }
    info = ti_find_indicator(*argv.offset(1 as std::os::raw::c_int as isize));
    if info.is_null() {
        printf(b"Couldn\'t find indicator: %s\n\x00" as *const u8 as
                   *const std::os::raw::c_char,
               *argv.offset(1 as std::os::raw::c_int as isize));
        return 1 as std::os::raw::c_int
    }
    let mut inputs: [*const std::os::raw::c_double; 5] =
        [0 as *const std::os::raw::c_double, 0 as *const std::os::raw::c_double,
         0 as *const std::os::raw::c_double, 0 as *const std::os::raw::c_double,
         0 as *const std::os::raw::c_double];
    let mut outputs: [*mut std::os::raw::c_double; 5] =
        [out[0 as std::os::raw::c_int as usize].as_mut_ptr(),
         out[1 as std::os::raw::c_int as usize].as_mut_ptr(),
         out[2 as std::os::raw::c_int as usize].as_mut_ptr(),
         out[3 as std::os::raw::c_int as usize].as_mut_ptr(),
         out[4 as std::os::raw::c_int as usize].as_mut_ptr()];
    let mut o: std::os::raw::c_int = 0 as std::os::raw::c_int;
    let mut h: std::os::raw::c_int = 0 as std::os::raw::c_int;
    let mut l: std::os::raw::c_int = 0 as std::os::raw::c_int;
    let mut c: std::os::raw::c_int = 0 as std::os::raw::c_int;
    let mut r: std::os::raw::c_int = 0 as std::os::raw::c_int;
    let mut r2: std::os::raw::c_int = 0 as std::os::raw::c_int;
    let mut v: std::os::raw::c_int = 0 as std::os::raw::c_int;
    let mut a: std::os::raw::c_int = 0 as std::os::raw::c_int;
    /* Setup the inputs. */
    let mut j: std::os::raw::c_int = 0;
    j = 0 as std::os::raw::c_int;
    while j < (*info).inputs {
        if strcmp((*info).input_names[j as usize],
                  b"open\x00" as *const u8 as *const std::os::raw::c_char) ==
               0 as std::os::raw::c_int {
            inputs[j as usize] = open.as_mut_ptr();
            o = 1 as std::os::raw::c_int
        } else if strcmp((*info).input_names[j as usize],
                         b"high\x00" as *const u8 as *const std::os::raw::c_char) ==
                      0 as std::os::raw::c_int {
            inputs[j as usize] = high.as_mut_ptr();
            h = 1 as std::os::raw::c_int
        } else if strcmp((*info).input_names[j as usize],
                         b"low\x00" as *const u8 as *const std::os::raw::c_char) ==
                      0 as std::os::raw::c_int {
            inputs[j as usize] = low.as_mut_ptr();
            l = 1 as std::os::raw::c_int
        } else if strcmp((*info).input_names[j as usize],
                         b"close\x00" as *const u8 as *const std::os::raw::c_char) ==
                      0 as std::os::raw::c_int {
            inputs[j as usize] = close.as_mut_ptr();
            c = 1 as std::os::raw::c_int
        } else if strcmp((*info).input_names[j as usize],
                         b"volume\x00" as *const u8 as *const std::os::raw::c_char) ==
                      0 as std::os::raw::c_int {
            inputs[j as usize] = volume.as_mut_ptr();
            v = 1 as std::os::raw::c_int
        } else if strcmp((*info).input_names[j as usize],
                         b"real\x00" as *const u8 as *const std::os::raw::c_char) ==
                      0 as std::os::raw::c_int {
            if r == 0 {
                inputs[j as usize] = close.as_mut_ptr();
                r = 1 as std::os::raw::c_int
            } else {
                inputs[j as usize] = open.as_mut_ptr();
                r2 = 1 as std::os::raw::c_int
            }
        } else {
            if (0 as std::os::raw::c_int == 0) as std::os::raw::c_int as std::os::raw::c_long != 0 {
                __assert_rtn((*::std::mem::transmute::<&[u8; 5],
                                                       &[std::os::raw::c_char; 5]>(b"main\x00")).as_ptr(),
                             b"sample.c\x00" as *const u8 as
                                 *const std::os::raw::c_char, 144 as std::os::raw::c_int,
                             b"0\x00" as *const u8 as *const std::os::raw::c_char);
            } else { };
        }
        j += 1
    }
    /* See if we need alternative inputs (for the indicators that can't take large numbers. */
    let mut alts: [*const std::os::raw::c_char; 8] =
        [b"acos\x00" as *const u8 as *const std::os::raw::c_char,
         b"asin\x00" as *const u8 as *const std::os::raw::c_char,
         b"atan\x00" as *const u8 as *const std::os::raw::c_char,
         b"cosh\x00" as *const u8 as *const std::os::raw::c_char,
         b"sinh\x00" as *const u8 as *const std::os::raw::c_char,
         b"tanh\x00" as *const u8 as *const std::os::raw::c_char,
         b"todeg\x00" as *const u8 as *const std::os::raw::c_char,
         0 as *const std::os::raw::c_char];
    let mut alt: *mut *const std::os::raw::c_char = alts.as_mut_ptr();
    while !(*alt).is_null() {
        if strcmp(*alt, (*info).name) == 0 as std::os::raw::c_int {
            r = 0 as std::os::raw::c_int;
            a = 1 as std::os::raw::c_int;
            j = 0 as std::os::raw::c_int;
            while j < (*info).inputs {
                inputs[j as usize] = alternative.as_mut_ptr();
                j += 1
            }
            break ;
        } else { alt = alt.offset(1) }
    }
    /* Set options, save offset. */
    let mut options: [std::os::raw::c_double; 10] = [0.; 10];
    let mut i_0: std::os::raw::c_int = 0;
    i_0 = 0 as std::os::raw::c_int;
    while i_0 < (*info).options {
        if argc < 3 as std::os::raw::c_int + i_0 {
            printf(b"*ERROR NOT ENOUGH OPTIONS*\n\x00" as *const u8 as
                       *const std::os::raw::c_char);
            return 1 as std::os::raw::c_int
        }
        options[i_0 as usize] =
            atof(*argv.offset((2 as std::os::raw::c_int + i_0) as isize));
        i_0 += 1
    }
    let mut start: std::os::raw::c_int =
        (*info).start.expect("non-null function pointer")(options.as_mut_ptr());
    /* Run it. */
    let ret: std::os::raw::c_int =
        (*info).indicator.expect("non-null function pointer")(15 as
                                                                  std::os::raw::c_int,
                                                              inputs.as_mut_ptr(),
                                                              options.as_mut_ptr(),
                                                              outputs.as_mut_ptr());
    if ret == 0 as std::os::raw::c_int {
        let mut i_1: std::os::raw::c_int = 0;
        let mut k: std::os::raw::c_int = 0;
        let mut bad: std::os::raw::c_int = 0 as std::os::raw::c_int;
        printf(b"date        \x00" as *const u8 as *const std::os::raw::c_char);
        if o != 0 {
            printf(b" open   \x00" as *const u8 as *const std::os::raw::c_char);
        }
        if h != 0 {
            printf(b" high   \x00" as *const u8 as *const std::os::raw::c_char);
        }
        if l != 0 {
            printf(b" low    \x00" as *const u8 as *const std::os::raw::c_char);
        }
        if c != 0 {
            printf(b" close  \x00" as *const u8 as *const std::os::raw::c_char);
        }
        if v != 0 {
            printf(b" volume \x00" as *const u8 as *const std::os::raw::c_char);
        }
        if r != 0 {
            printf(b" input  \x00" as *const u8 as *const std::os::raw::c_char);
        }
        if r2 != 0 {
            printf(b" input2  \x00" as *const u8 as *const std::os::raw::c_char);
        }
        if a != 0 {
            printf(b" input  \x00" as *const u8 as *const std::os::raw::c_char);
        }
        i_1 = 0 as std::os::raw::c_int;
        while i_1 < (*info).outputs {
            printf(b" %s\x00" as *const u8 as *const std::os::raw::c_char,
                   (*info).output_names[i_1 as usize]);
            i_1 += 1
        }
        printf(b"\n\x00" as *const u8 as *const std::os::raw::c_char);
        i_1 = 0 as std::os::raw::c_int;
        while i_1 < 15 as std::os::raw::c_int {
            printf(b"%s\x00" as *const u8 as *const std::os::raw::c_char,
                   datet[i_1 as usize]);
            if o != 0 {
                printf(b" %8.2f\x00" as *const u8 as *const std::os::raw::c_char,
                       open[i_1 as usize]);
            }
            if h != 0 {
                printf(b" %8.2f\x00" as *const u8 as *const std::os::raw::c_char,
                       high[i_1 as usize]);
            }
            if l != 0 {
                printf(b" %8.2f\x00" as *const u8 as *const std::os::raw::c_char,
                       low[i_1 as usize]);
            }
            if c != 0 {
                printf(b" %8.2f\x00" as *const u8 as *const std::os::raw::c_char,
                       close[i_1 as usize]);
            }
            if v != 0 {
                printf(b" %8.0f\x00" as *const u8 as *const std::os::raw::c_char,
                       volume[i_1 as usize]);
            }
            if r != 0 {
                printf(b" %8.2f\x00" as *const u8 as *const std::os::raw::c_char,
                       close[i_1 as usize]);
            }
            if r2 != 0 {
                printf(b" %8.2f\x00" as *const u8 as *const std::os::raw::c_char,
                       open[i_1 as usize]);
            }
            if a != 0 {
                printf(b" %8.2f\x00" as *const u8 as *const std::os::raw::c_char,
                       alternative[i_1 as usize]);
            }
            if i_1 >= start {
                k = 0 as std::os::raw::c_int;
                while k < (*info).outputs {
                    if out[k as usize][(i_1 - start) as usize] !=
                           out[k as usize][(i_1 - start) as usize] {
                        bad = 1 as std::os::raw::c_int
                    }
                    printf(b" %8.3f\x00" as *const u8 as *const std::os::raw::c_char,
                           out[k as usize][(i_1 - start) as usize]);
                    k += 1
                }
            }
            printf(b"\n\x00" as *const u8 as *const std::os::raw::c_char);
            i_1 += 1
        }
        if bad != 0 {
            printf(b"\nERROR NaN in outputs (%s).\n\x00" as *const u8 as
                       *const std::os::raw::c_char, (*info).name);
            return 1 as std::os::raw::c_int
        }
        return 0 as std::os::raw::c_int
    } else {
        if ret == 1 as std::os::raw::c_int {
            printf(b"*ERROR INVALID OPTION*\n\x00" as *const u8 as
                       *const std::os::raw::c_char);
        } else {
            printf(b"*ERROR*\n\x00" as *const u8 as *const std::os::raw::c_char);
        }
        return 1 as std::os::raw::c_int
    };
}