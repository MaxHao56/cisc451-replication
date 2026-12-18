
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
pub unsafe extern "C" fn ti_rsi_start(options: *const f64) -> i32 {
    (*options) as i32
}
#[no_mangle]
pub unsafe extern "C" fn ti_rsi(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    let input = *inputs.offset(0);
    let period = *options.offset(0) as i32;
    let output = *outputs.offset(0);
    let per = 1.0f64 / period as f64;

    if period < 1 {
        return 1;
    }
    if size <= ti_rsi_start(options) as i32 {
        return 0;
    }

    let mut smooth_up = 0.0f64;
    let mut smooth_down = 0.0f64;

    for i in 1..=period {
        let upward = if *input.offset(i as isize) > *input.offset((i - 1) as isize) {
            *input.offset(i as isize) - *input.offset((i - 1) as isize)
        } else {
            0.0f64
        };
        let downward = if *input.offset(i as isize) < *input.offset((i - 1) as isize) {
            *input.offset((i - 1) as isize) - *input.offset(i as isize)
        } else {
            0.0f64
        };
        smooth_up += upward;
        smooth_down += downward;
    }

    smooth_up /= period as f64;
    smooth_down /= period as f64;

    *output.offset(0) = 100.0f64 * (smooth_up / (smooth_up + smooth_down));

    for i in period + 1..size {
        let upward = if *input.offset(i as isize) > *input.offset((i - 1) as isize) {
            *input.offset(i as isize) - *input.offset((i - 1) as isize)
        } else {
            0.0f64
        };
        let downward = if *input.offset(i as isize) < *input.offset((i - 1) as isize) {
            *input.offset((i - 1) as isize) - *input.offset(i as isize)
        } else {
            0.0f64
        };
        smooth_up = (upward - smooth_up) * per + smooth_up;
        smooth_down = (downward - smooth_down) * per + smooth_down;
        *output.offset((i - ti_rsi_start(options) as i32) as isize) = 100.0f64 * (smooth_up / (smooth_up + smooth_down));
    }

    if (output.offset_from(*outputs.offset(0)) as i64) != (size - ti_rsi_start(options) as i32) as i64 {
        __assert_rtn(
            b"ti_rsi\x00".as_ptr() as *const i8,
            b"indicators/rsi.c\x00".as_ptr() as *const i8,
            66,
            b"output - outputs[0] == size - ti_rsi_start(options)\x00".as_ptr() as *const i8,
        );
    }

    0
}
