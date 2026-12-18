
extern "C" {
    
    fn sqrt(_: std::os::raw::c_double) -> std::os::raw::c_double;
    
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
pub unsafe extern "C" fn ti_stddev_start(mut options: *const std::os::raw::c_double)
 -> std::os::raw::c_int {
    return *options.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int -
               1 as std::os::raw::c_int;
}
#[no_mangle]
pub extern "C" fn ti_stddev(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    unsafe {
        let input = *inputs.offset(0);
        let period = *options.offset(0) as i32;
        let output = *outputs.offset(0);

        let scale = 1.0 / period as f64;

        if period < 1 {
            return 1;
        }
        if size <= ti_stddev_start(options) {
            return 0;
        }

        let mut sum = 0.0;
        let mut sum2 = 0.0;

        for i in 0..period {
            sum += *input.offset(i as isize);
            sum2 += *input.offset(i as isize) * *input.offset(i as isize);
        }

        let mut s2s2 = sum2 * scale - sum * scale * (sum * scale);
        if s2s2 > 0.0 {
            s2s2 = sqrt(s2s2);
        }

        *output.offset(0) = s2s2;

        for i in period..size {
            sum += *input.offset(i as isize);
            sum2 += *input.offset(i as isize) * *input.offset(i as isize);
            sum -= *input.offset((i - period) as isize);
            sum2 -= *input.offset((i - period) as isize) * *input.offset((i - period) as isize);

            let mut s2s2_0 = sum2 * scale - sum * scale * (sum * scale);
            if s2s2_0 > 0.0 {
                s2s2_0 = sqrt(s2s2_0);
            }

            *output.offset((i - period + 1) as isize) = s2s2_0;
        }

        assert_eq!(
            (output.offset((size - ti_stddev_start(options) -1) as isize)).offset_from(output),
            (size - ti_stddev_start(options) -1) as isize
        );
    }

    0
}
