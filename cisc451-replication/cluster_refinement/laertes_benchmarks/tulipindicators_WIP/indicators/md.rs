
extern "C" {
    
    fn fabs(_: std::os::raw::c_double) -> std::os::raw::c_double;
    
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
pub unsafe extern "C" fn ti_md_start(mut options: *const std::os::raw::c_double)
 -> std::os::raw::c_int {
    return *options.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int -
               1 as std::os::raw::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ti_md(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    let input: *const f64 = *inputs.offset(0);
    let period: i32 = *options.offset(0) as i32;
    let mut output: *mut f64 = *outputs.offset(0);
    let scale: f64 = 1.0f64 / period as f64;

    if period < 1 {
        return 1;
    }
    if size <= ti_md_start(options) {
        return 0;
    }

    let mut sum: f64 = 0.0;
    let mut i: i32 = 0;

    while i < size {
        let today: f64 = *input.offset(i as isize);
        sum += today;
        if i >= period {
            sum -= *input.offset((i - period) as isize);
        }
        let avg: f64 = sum * scale;
        if i >= period - 1 {
            let mut acc: f64 = 0.0;
            let mut j: i32 = 0;
            while j < period {
                acc += fabs(avg - *input.offset((i - j) as isize));
                j += 1;
            }
            *output = acc * scale;
            output = output.offset(1);
        }
        i += 1;
    }

    assert!(output.offset_from(*outputs.offset(0)) == (size - ti_md_start(options)) as isize);

    0
}
