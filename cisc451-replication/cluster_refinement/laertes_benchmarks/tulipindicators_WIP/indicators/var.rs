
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
pub extern "C" fn ti_var_start(options: *const f64) -> i32 {
    unsafe { *options.offset(0) as i32 - 1 }
}
#[no_mangle]
pub extern "C" fn ti_var(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    unsafe {
        let input: *const f64 = *inputs.offset(0);
        let period: i32 = *options.offset(0) as i32;
        let mut output: *mut f64 = *outputs.offset(0);
        let scale: f64 = 1.0 / period as f64;

        if period < 1 {
            return 1;
        }
        if size <= ti_var_start(options) {
            return 0;
        }

        let mut sum: f64 = 0.0;
        let mut sum2: f64 = 0.0;

        for i in 0..period {
            sum += *input.offset(i as isize);
            sum2 += *input.offset(i as isize) * *input.offset(i as isize);
        }

        *output = sum2 * scale - sum * scale * (sum * scale);
        output = output.offset(1);

        for i in period..size {
            sum += *input.offset(i as isize);
            sum2 += *input.offset(i as isize) * *input.offset(i as isize);
            sum -= *input.offset((i - period) as isize);
            sum2 -= *input.offset((i - period) as isize) * *input.offset((i - period) as isize);

            *output = sum2 * scale - sum * scale * (sum * scale);
            output = output.offset(1);
        }

        debug_assert!(
            output.offset_from(*outputs.offset(0)) as i64 == (size - ti_var_start(options)) as i64,
            "output - outputs[0] == size - ti_var_start(options)"
        );

        0
    }
}
