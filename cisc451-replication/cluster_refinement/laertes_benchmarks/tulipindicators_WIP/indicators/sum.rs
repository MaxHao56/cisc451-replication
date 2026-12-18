
extern "C" {
    
    fn __assert_rtn(_: *const std::os::raw::c_char, _: *const std::os::raw::c_char,
                    _: std::os::raw::c_int, _: *const std::os::raw::c_char) -> !;
}
/*
 * Tulip Indicators
 * https://tulipindicators.org/
 * Copyright (c) 2010-2017 Tulip Charts LLC
 * Lewis Van Winkle (LV@tulipcharts.org)
 *
 * This file is part of Tulip Indicators.
 *
 * Tulip Indicators is free software: you can redistribute it and/or modify it
 * under the terms of the GNU Lesser General Public License as published by the
 * Free Software Foundation, either version 3 of the License, or (at your
 * option) any later version.
 *
 * Tulip Indicators is distributed in the hope that it will be useful, but
 * WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
 * FITNESS FOR A PARTICULAR PURPOSE.  See the GNU Lesser General Public License
 * for more details.
 *
 * You should have received a copy of the GNU Lesser General Public License
 * along with Tulip Indicators.  If not, see <http://www.gnu.org/licenses/>.
 *
 */
#[no_mangle]
pub unsafe extern "C" fn ti_sum_start(options: *const f64) -> i32 {
    *options.offset(0) as i32 - 1
}
#[no_mangle]
pub unsafe extern "C" fn ti_sum(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    let input = unsafe { *inputs.offset(0) };
    let period = unsafe { *options.offset(0) as i32 };
    let output = unsafe { *outputs.offset(0) };

    if period < 1 {
        return 1;
    }
    if size <= ti_sum_start(options) {
        return 0;
    }

    let mut sum = 0.0;
    for i in 0..period {
        sum += unsafe { *input.offset(i as isize) };
    }

    unsafe {
        *output = sum;
    }

    let mut output_ptr = unsafe { output.offset(1) };

    for i in period..size {
        unsafe {
            sum += *input.offset(i as isize);
            sum -= *input.offset((i - period) as isize);
            *output_ptr = sum;
            output_ptr = output_ptr.offset(1);
        }
    }

    let outputs_start = unsafe { *outputs.offset(0) };
    let diff = unsafe { output_ptr.offset_from(outputs_start) };

    if diff != (size - ti_sum_start(options)) as isize {
        unsafe {
            __assert_rtn(
                (b"ti_sum\x00").as_ptr() as *const i8,
                b"indicators/sum.c\x00" as *const u8 as *const i8,
                56,
                b"output - outputs[0] == size - ti_sum_start(options)\x00" as *const u8
                    as *const i8,
            );
        }
    }

    0
}
