pub unsafe extern "C" fn ti_wilders(mut size: std::os::raw::c_int,
                                    mut inputs: *const *const std::os::raw::c_double,
                                    mut options: *const std::os::raw::c_double,
                                    mut outputs: *const *mut std::os::raw::c_double)
 -> std::os::raw::c_int {
    let mut input: *const std::os::raw::c_double =
        *inputs.offset(0 as std::os::raw::c_int as isize);
    let period: std::os::raw::c_int =
        *options.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int;
    let mut output: *mut std::os::raw::c_double =
        *outputs.offset(0 as std::os::raw::c_int as isize);
    if period < 1 as std::os::raw::c_int { return 1 as std::os::raw::c_int }
    if size <= ti_wilders_start(options) { return 0 as std::os::raw::c_int }
    let per: std::os::raw::c_double = 1.0f64 / period as std::os::raw::c_double;
    let mut sum: std::os::raw::c_double = 0 as std::os::raw::c_int as std::os::raw::c_double;
    let mut i: std::os::raw::c_int = 0;
    i = 0 as std::os::raw::c_int;
    while i < period { sum += *input.offset(i as isize); i += 1 }
    let mut val: std::os::raw::c_double = sum / period as std::os::raw::c_double;
    let fresh0 = output;
    output = output.offset(1);
    *fresh0 = val;
    i = period;
    while i < size {
        val = (*input.offset(i as isize) - val) * per + val;
        let fresh1 = output;
        output = output.offset(1);
        *fresh1 = val;
        i += 1
    }
    if !(output.offset_from(*outputs.offset(0 as std::os::raw::c_int as
                                                         isize)) as
             std::os::raw::c_long ==
             (size - ti_wilders_start(options)) as std::os::raw::c_long) as
           std::os::raw::c_int as std::os::raw::c_long != 0 {
        __assert_rtn((*::std::mem::transmute::<&[u8; 11],
                                               &[std::os::raw::c_char; 11]>(b"ti_wilders\x00")).as_ptr(),
                     b"indicators/wilders.c\x00" as *const u8 as
                         *const std::os::raw::c_char, 60 as std::os::raw::c_int,
                     b"output - outputs[0] == size - ti_wilders_start(options)\x00"
                         as *const u8 as *const std::os::raw::c_char);
    } else { };
    return 0 as std::os::raw::c_int;
}