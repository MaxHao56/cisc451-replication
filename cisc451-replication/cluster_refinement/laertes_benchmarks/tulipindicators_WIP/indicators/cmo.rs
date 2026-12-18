
extern "C" {
    
    fn __assert_rtn(_: *const std::os::raw::c_char, _: *const std::os::raw::c_char,
                    _: std::os::raw::c_int, _: *const std::os::raw::c_char) -> !;
}
#[no_mangle]
#[no_mangle]
pub extern "C" fn ti_cmo_start(options: *const f64) -> i32 {
    unsafe { *options.offset(0) as i32 }
}
#[no_mangle]
#[no_mangle]
pub extern "C" fn ti_cmo(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    unsafe {
        let input: *const f64 = *inputs.offset(0);
        let output: *mut f64 = *outputs.offset(0);
        let period: i32 = *options.offset(0) as i32;

        if period < 1 {
            return 1;
        }
        if size <= ti_cmo_start(options) {
            return 0;
        }

        let mut up_sum: f64 = 0.0;
        let mut down_sum: f64 = 0.0;
        let mut i: i32 = 1;

        while i <= period {
            up_sum += if *input.offset(i as isize) > *input.offset((i - 1) as isize) {
                *input.offset(i as isize) - *input.offset((i - 1) as isize)
            } else {
                0.0
            };
            down_sum += if *input.offset(i as isize) < *input.offset((i - 1) as isize) {
                *input.offset((i - 1) as isize) - *input.offset(i as isize)
            } else {
                0.0
            };
            i += 1;
        }

        *output = 100.0 * (up_sum - down_sum) / (up_sum + down_sum);
        let mut output = output.offset(1);

        i = period + 1;
        while i < size {
            up_sum -= if *input.offset((i - period) as isize) > *input.offset((i - period - 1) as isize) {
                *input.offset((i - period) as isize) - *input.offset((i - period - 1) as isize)
            } else {
                0.0
            };
            down_sum -= if *input.offset((i - period) as isize) < *input.offset((i - period - 1) as isize) {
                *input.offset((i - period - 1) as isize) - *input.offset((i - period) as isize)
            } else {
                0.0
            };
            up_sum += if *input.offset(i as isize) > *input.offset((i - 1) as isize) {
                *input.offset(i as isize) - *input.offset((i - 1) as isize)
            } else {
                0.0
            };
            down_sum += if *input.offset(i as isize) < *input.offset((i - 1) as isize) {
                *input.offset((i - 1) as isize) - *input.offset(i as isize)
            } else {
                0.0
            };

            *output = 100.0 * (up_sum - down_sum) / (up_sum + down_sum);
            output = output.offset(1);
            i += 1;
        }

        debug_assert!(
            output.offset_from(*outputs.offset(0)) as i64
                == (size - ti_cmo_start(options)) as i64,
            "output - outputs[0] == size - ti_cmo_start(options)"
        );

        0
    }
}
