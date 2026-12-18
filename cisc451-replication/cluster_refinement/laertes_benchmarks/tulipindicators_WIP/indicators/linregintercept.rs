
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
pub unsafe extern "C" fn ti_linregintercept_start(mut options:
                                                      *const std::os::raw::c_double)
 -> std::os::raw::c_int {
    return *options.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int -
               1 as std::os::raw::c_int;
}
#[no_mangle]
pub extern "C" fn ti_linregintercept(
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
        if size <= ti_linregintercept_start(options) {
            return 0;
        }

        let mut x = 0.0;
        let mut x2 = 0.0;
        let mut y = 0.0;
        let mut xy = 0.0;
        let p = 1.0 / period as f64;

        let mut i = 0;
        while i < period - 1 {
            x += (i + 1) as f64;
            x2 += ((i + 1) * (i + 1)) as f64;
            xy += *input.offset(i as isize) * (i + 1) as f64;
            y += *input.offset(i as isize);
            i += 1;
        }

        x += period as f64;
        x2 += (period * period) as f64;

        let bd = 1.0 / (period as f64 * x2 - x * x);

        i = period - 1;
        while i < size {
            xy += *input.offset(i as isize) * period as f64;
            y += *input.offset(i as isize);

            let b = (period as f64 * xy - x * y) * bd;
            let a = (y - b * x) * p;

            *output = a + b * 1.0;
            output = output.offset(1);

            xy -= y;
            y -= *input.offset((i - period + 1) as isize);

            i += 1;
        }

        if output.offset_from(*outputs.offset(0)) != (size - ti_linregintercept_start(options)) as isize {
            __assert_rtn(
                (b"ti_linregintercept\x00").as_ptr() as *const i8,
                b"indicators/linregintercept.c\x00" as *const u8 as *const i8,
                43,
                b"output - outputs[0] == size - ti_linregintercept_start(options)\x00" as *const u8 as *const i8,
            );
        }

        0
    }
}
