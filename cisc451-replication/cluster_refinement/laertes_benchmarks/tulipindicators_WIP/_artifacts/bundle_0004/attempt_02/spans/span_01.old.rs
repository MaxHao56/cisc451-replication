pub unsafe extern "C" fn ti_vwma(mut size: std::os::raw::c_int,
                                 mut inputs: *const *const std::os::raw::c_double,
                                 mut options: *const std::os::raw::c_double,
                                 mut outputs: *const *mut std::os::raw::c_double)
 -> std::os::raw::c_int {
    let mut input: *const std::os::raw::c_double =
        *inputs.offset(0 as std::os::raw::c_int as isize);
    let mut volume: *const std::os::raw::c_double =
        *inputs.offset(1 as std::os::raw::c_int as isize);
    let period: std::os::raw::c_int =
        *options.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int;
    let mut output: *mut std::os::raw::c_double =
        *outputs.offset(0 as std::os::raw::c_int as isize);
    if period < 1 as std::os::raw::c_int { return 1 as std::os::raw::c_int }
    if size <= ti_vwma_start(options) { return 0 as std::os::raw::c_int }
    let mut sum: std::os::raw::c_double = 0 as std::os::raw::c_int as std::os::raw::c_double;
    let mut vsum: std::os::raw::c_double = 0 as std::os::raw::c_int as std::os::raw::c_double;
    let mut i: std::os::raw::c_int = 0;
    i = 0 as std::os::raw::c_int;
    while i < period {
        sum += *input.offset(i as isize) * *volume.offset(i as isize);
        vsum += *volume.offset(i as isize);
        i += 1
    }
    let fresh0 = output;
    output = output.offset(1);
    *fresh0 = sum / vsum;
    i = period;
    while i < size {
        sum += *input.offset(i as isize) * *volume.offset(i as isize);
        sum -=
            *input.offset((i - period) as isize) *
                *volume.offset((i - period) as isize);
        vsum += *volume.offset(i as isize);
        vsum -= *volume.offset((i - period) as isize);
        let fresh1 = output;
        output = output.offset(1);
        *fresh1 = sum / vsum;
        i += 1
    }
    if !(output.offset_from(*outputs.offset(0 as std::os::raw::c_int as
                                                         isize)) as
             std::os::raw::c_long == (size - ti_vwma_start(options)) as std::os::raw::c_long)
           as std::os::raw::c_int as std::os::raw::c_long != 0 {
        __assert_rtn((*::std::mem::transmute::<&[u8; 8],
                                               &[std::os::raw::c_char; 8]>(b"ti_vwma\x00")).as_ptr(),
                     b"indicators/vwma.c\x00" as *const u8 as
                         *const std::os::raw::c_char, 64 as std::os::raw::c_int,
                     b"output - outputs[0] == size - ti_vwma_start(options)\x00"
                         as *const u8 as *const std::os::raw::c_char);
    } else { };
    return 0 as std::os::raw::c_int;
}