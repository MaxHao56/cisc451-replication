pub unsafe extern "C" fn ti_mass(mut size: std::os::raw::c_int,
                                 mut inputs: *const *const std::os::raw::c_double,
                                 mut options: *const std::os::raw::c_double,
                                 mut outputs: *const *mut std::os::raw::c_double)
 -> std::os::raw::c_int {
    let mut high: *const std::os::raw::c_double =
        *inputs.offset(0 as std::os::raw::c_int as isize);
    let mut low: *const std::os::raw::c_double =
        *inputs.offset(1 as std::os::raw::c_int as isize);
    let period: std::os::raw::c_int =
        *options.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int;
    let mut output: *mut std::os::raw::c_double =
        *outputs.offset(0 as std::os::raw::c_int as isize);
    if period < 1 as std::os::raw::c_int { return 1 as std::os::raw::c_int }
    if size <= ti_mass_start(options) { return 0 as std::os::raw::c_int }
    /*mass uses a hard-coded 9 period for the ema*/
    let per: std::os::raw::c_double =
        2 as std::os::raw::c_int as std::os::raw::c_double /
            (9.0f64 + 1 as std::os::raw::c_int as std::os::raw::c_double);
    let per1: std::os::raw::c_double = 1.0f64 - per;
    /*Calculate EMA(h-l)*/
    let mut ema: std::os::raw::c_double =
        *high.offset(0 as std::os::raw::c_int as isize) -
            *low.offset(0 as std::os::raw::c_int as isize);
    /*Calculate EMA(EMA(h-l))*/
    let mut ema2: std::os::raw::c_double = ema;
    let mut sum: *mut ti_buffer = ti_buffer_new(period);
    let mut i: std::os::raw::c_int = 0;
    i = 0 as std::os::raw::c_int;
    while i < size {
        let mut hl: std::os::raw::c_double =
            *high.offset(i as isize) - *low.offset(i as isize);
        ema = ema * per1 + hl * per;
        if i == 8 as std::os::raw::c_int { ema2 = ema }
        if i >= 8 as std::os::raw::c_int {
            ema2 = ema2 * per1 + ema * per;
            if i >= 16 as std::os::raw::c_int {
                if (*sum).pushes >= (*sum).size {
                    (*sum).sum -=
                        *(*sum).vals.as_mut_ptr().offset((*sum).index as
                                                             isize)
                }
                (*sum).sum += ema / ema2;
                *(*sum).vals.as_mut_ptr().offset((*sum).index as isize) =
                    ema / ema2;
                (*sum).pushes += 1 as std::os::raw::c_int;
                (*sum).index = (*sum).index + 1 as std::os::raw::c_int;
                if (*sum).index >= (*sum).size {
                    (*sum).index = 0 as std::os::raw::c_int
                }
                if i >= 16 as std::os::raw::c_int + period - 1 as std::os::raw::c_int {
                    let fresh0 = output;
                    output = output.offset(1);
                    *fresh0 = (*sum).sum
                }
            }
        }
        i += 1
    }
    ti_buffer_free(sum);
    if !(output.offset_from(*outputs.offset(0 as std::os::raw::c_int as
                                                         isize)) as
             std::os::raw::c_long == (size - ti_mass_start(options)) as std::os::raw::c_long)
           as std::os::raw::c_int as std::os::raw::c_long != 0 {
        __assert_rtn((*::std::mem::transmute::<&[u8; 8],
                                               &[std::os::raw::c_char; 8]>(b"ti_mass\x00")).as_ptr(),
                     b"indicators/mass.c\x00" as *const u8 as
                         *const std::os::raw::c_char, 80 as std::os::raw::c_int,
                     b"output - outputs[0] == size - ti_mass_start(options)\x00"
                         as *const u8 as *const std::os::raw::c_char);
    } else { };
    return 0 as std::os::raw::c_int;
}