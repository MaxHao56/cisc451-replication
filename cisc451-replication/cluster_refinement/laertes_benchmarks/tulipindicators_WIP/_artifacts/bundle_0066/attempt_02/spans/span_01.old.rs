pub unsafe extern "C" fn ti_hma(mut size: std::os::raw::c_int,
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
    if size <= ti_hma_start(options) { return 0 as std::os::raw::c_int }
    /* HMA(input, N) = WMA((2 * WMA(input, N/2) - WMA(input, N)), sqrt(N)) */
    /* Need to do three WMAs, with periods N, N/2, and sqrt N.*/
    let period2: std::os::raw::c_int =
        period / 2 as std::os::raw::c_int; /* Flat sum of previous numbers. */
    let periodsqrt: std::os::raw::c_int =
        sqrt(period as std::os::raw::c_double) as
            std::os::raw::c_int; /* Weighted sum of previous numbers. */
    let weights: std::os::raw::c_double =
        (period * (period + 1 as std::os::raw::c_int) / 2 as std::os::raw::c_int) as
            std::os::raw::c_double;
    let weights2: std::os::raw::c_double =
        (period2 * (period2 + 1 as std::os::raw::c_int) / 2 as std::os::raw::c_int) as
            std::os::raw::c_double;
    let weightssqrt: std::os::raw::c_double =
        (periodsqrt * (periodsqrt + 1 as std::os::raw::c_int) / 2 as std::os::raw::c_int) as
            std::os::raw::c_double;
    let mut sum: std::os::raw::c_double = 0 as std::os::raw::c_int as std::os::raw::c_double;
    let mut weight_sum: std::os::raw::c_double = 0 as std::os::raw::c_int as std::os::raw::c_double;
    let mut sum2: std::os::raw::c_double = 0 as std::os::raw::c_int as std::os::raw::c_double;
    let mut weight_sum2: std::os::raw::c_double = 0 as std::os::raw::c_int as std::os::raw::c_double;
    let mut sumsqrt: std::os::raw::c_double = 0 as std::os::raw::c_int as std::os::raw::c_double;
    let mut weight_sumsqrt: std::os::raw::c_double =
        0 as std::os::raw::c_int as std::os::raw::c_double;
    /* Setup up the WMA(period) and WMA(period/2) on the input. */
    let mut i: std::os::raw::c_int = 0;
    i = 0 as std::os::raw::c_int;
    while i < period - 1 as std::os::raw::c_int {
        weight_sum +=
            *input.offset(i as isize) *
                (i + 1 as std::os::raw::c_int) as std::os::raw::c_double;
        sum += *input.offset(i as isize);
        if i >= period - period2 {
            weight_sum2 +=
                *input.offset(i as isize) *
                    (i + 1 as std::os::raw::c_int - (period - period2)) as
                        std::os::raw::c_double;
            sum2 += *input.offset(i as isize)
        }
        i += 1
    }
    let mut buff: *mut ti_buffer = ti_buffer_new(periodsqrt);
    i = period - 1 as std::os::raw::c_int;
    while i < size {
        weight_sum += *input.offset(i as isize) * period as std::os::raw::c_double;
        sum += *input.offset(i as isize);
        weight_sum2 += *input.offset(i as isize) * period2 as std::os::raw::c_double;
        sum2 += *input.offset(i as isize);
        let wma: std::os::raw::c_double = weight_sum / weights;
        let wma2: std::os::raw::c_double = weight_sum2 / weights2;
        let diff: std::os::raw::c_double =
            2 as std::os::raw::c_int as std::os::raw::c_double * wma2 - wma;
        weight_sumsqrt += diff * periodsqrt as std::os::raw::c_double;
        sumsqrt += diff;
        *(*buff).vals.as_mut_ptr().offset((*buff).index as isize) = diff;
        (*buff).index = (*buff).index + 1 as std::os::raw::c_int;
        if (*buff).index >= (*buff).size { (*buff).index = 0 as std::os::raw::c_int }
        if i >= period - 1 as std::os::raw::c_int + (periodsqrt - 1 as std::os::raw::c_int) {
            let fresh0 = output;
            output = output.offset(1);
            *fresh0 = weight_sumsqrt / weightssqrt;
            weight_sumsqrt -= sumsqrt;
            sumsqrt -=
                *(*buff).vals.as_mut_ptr().offset((((*buff).index +
                                                        (*buff).size -
                                                        1 as std::os::raw::c_int +
                                                        1 as std::os::raw::c_int) %
                                                       (*buff).size) as isize)
        } else { weight_sumsqrt -= sumsqrt }
        weight_sum -= sum;
        sum -= *input.offset((i - period + 1 as std::os::raw::c_int) as isize);
        weight_sum2 -= sum2;
        sum2 -= *input.offset((i - period2 + 1 as std::os::raw::c_int) as isize);
        i += 1
    }
    ti_buffer_free(buff);
    if !(output.offset_from(*outputs.offset(0 as std::os::raw::c_int as
                                                         isize)) as
             std::os::raw::c_long == (size - ti_hma_start(options)) as std::os::raw::c_long)
           as std::os::raw::c_int as std::os::raw::c_long != 0 {
        __assert_rtn((*::std::mem::transmute::<&[u8; 7],
                                               &[std::os::raw::c_char; 7]>(b"ti_hma\x00")).as_ptr(),
                     b"indicators/hma.c\x00" as *const u8 as
                         *const std::os::raw::c_char, 111 as std::os::raw::c_int,
                     b"output - outputs[0] == size - ti_hma_start(options)\x00"
                         as *const u8 as *const std::os::raw::c_char);
    } else { };
    return 0 as std::os::raw::c_int;
}