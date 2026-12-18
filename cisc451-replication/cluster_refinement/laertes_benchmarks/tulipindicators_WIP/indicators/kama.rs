
extern "C" {
    
    fn fabs(_: std::os::raw::c_double) -> std::os::raw::c_double;
    
    fn pow(_: std::os::raw::c_double, _: std::os::raw::c_double) -> std::os::raw::c_double;
    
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
pub unsafe extern "C" fn ti_kama_start(mut options: *const std::os::raw::c_double)
 -> std::os::raw::c_int {
    return *options.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int -
               1 as std::os::raw::c_int;
}
#[no_mangle]
pub extern "C" fn ti_kama(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    unsafe {
        let input = *inputs.offset(0);
        let period = *options.offset(0) as i32;
        let outputs_ptr = *outputs.offset(0);

        if period < 1 {
            return 1;
        }
        if size <= ti_kama_start(options) {
            return 0;
        }

        let short_per = 2.0 / (2.0 + 1.0);
        let long_per = 2.0 / (30.0 + 1.0);

        let mut sum = 0.0;
        for i in 1..period {
            sum += (*input.offset(i as isize) - *input.offset((i - 1) as isize)).abs();
        }

        let mut kama;
        kama = *input.offset((period - 1) as isize);
        *outputs_ptr = kama;

        let mut output = outputs_ptr.offset(1);

        let mut er;
        let mut sc;

        for i in period..size {
            sum += (*input.offset(i as isize) - *input.offset((i - 1) as isize)).abs();
            if i > period {
                sum -= (*input.offset((i - period) as isize) - *input.offset((i - period - 1) as isize)).abs();
            }

            if sum != 0.0 {
                er = (*input.offset(i as isize) - *input.offset((i - period) as isize)).abs() / sum;
            } else {
                er = 1.0;
            }

            sc = (er * (short_per - long_per) + long_per).powi(2);
            kama += sc * (*input.offset(i as isize) - kama);
            *output = kama;
            output = output.offset(1);
        }

        assert!(
            output.offset_from(outputs_ptr) == (size - ti_kama_start(options)) as isize,
            "output - outputs[0] == size - ti_kama_start(options)"
        );
    }

    0
}
