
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
pub extern "C" fn ti_linreg_start(options: *const f64) -> i32 {
    unsafe {
        (*options.offset(0) as i32) - 1
    }
}
#[no_mangle]
pub extern "C" fn ti_linreg(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    unsafe {
        let input = *inputs.offset(0);
        let period = *options.offset(0) as i32;
        let mut output = *outputs.offset(0);

        if period < 1 {
            return 1;
        }
        if size <= ti_linreg_start(options) {
            return 0;
        }

        let mut x: f64 = 0.0;
        let mut x2: f64 = 0.0;
        let mut y: f64 = 0.0;
        let mut xy: f64 = 0.0;
        let p: f64 = 1.0 / period as f64;

        for i in 0..period - 1 {
            x += (i + 1) as f64;
            x2 += ((i + 1) * (i + 1)) as f64;
            xy += *input.offset(i as isize) * (i + 1) as f64;
            y += *input.offset(i as isize);
        }

        x += period as f64;
        x2 += (period * period) as f64;

        let bd: f64 = 1.0 / (period as f64 * x2 - x * x);

        for i in period - 1..size {
            xy += *input.offset(i as isize) * period as f64;
            y += *input.offset(i as isize);

            let b: f64 = (period as f64 * xy - x * y) * bd;
            let a: f64 = (y - b * x) * p;

            *output = a + b * period as f64;
            output = output.offset(1);

            xy -= y;
            y -= *input.offset((i - period + 1) as isize);
        }

        assert_eq!(output.offset_from(*outputs.offset(0)), (size - ti_linreg_start(options)) as isize, "output - outputs[0] == size - ti_linreg_start(options)");
    }

    0
}
