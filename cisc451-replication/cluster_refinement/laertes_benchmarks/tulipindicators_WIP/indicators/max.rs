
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
pub extern "C" fn ti_max_start(options: *const f64) -> i32 {
    let options_slice = unsafe { std::slice::from_raw_parts(options, 1) };
    ti_max_start_inner(options_slice)
}

fn ti_max_start_inner(options: &[f64]) -> i32 {
    options[0] as i32 - 1
}
#[no_mangle]
pub extern "C" fn ti_max(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    unsafe {
        let input = *inputs.offset(0);
        let period = *options.offset(0) as i32;
        let output = *outputs.offset(0);

        if period < 1 {
            return 1;
        }
        if size <= ti_max_start(options) {
            return 0;
        }

        let mut trail = 0;
        let mut maxi = -1;
        let mut max = *input.offset(0);
        let mut i = period - 1;
        let mut j: i32;

        while i < size {
            let bar = *input.offset(i as isize);
            if maxi < trail {
                maxi = trail;
                max = *input.offset(maxi as isize);
                j = trail;
                loop {
                    j += 1;
                    if !(j <= i) {
                        break;
                    }
                    let bar = *input.offset(j as isize);
                    if bar >= max {
                        max = bar;
                        maxi = j;
                    }
                }
            } else if bar >= max {
                maxi = i;
                max = bar;
            }
            *output.offset((i - ti_max_start(options)) as isize) = max;
            i += 1;
            trail += 1;
        }

        assert_eq!(
            output.offset_from(*outputs.offset(0)) as i64,
            (size - ti_max_start(options)) as i64,
            "output - outputs[0] == size - ti_max_start(options)"
        );

        0
    }
}
