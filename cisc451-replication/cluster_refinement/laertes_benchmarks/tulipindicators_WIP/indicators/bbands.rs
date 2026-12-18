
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
pub unsafe extern "C" fn ti_bbands_start(mut options: *const std::os::raw::c_double)
 -> std::os::raw::c_int {
    return *options.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int -
               1 as std::os::raw::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ti_bbands(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    let inputs_slice = unsafe { std::slice::from_raw_parts(inputs, 1) };
    let options_slice = unsafe { std::slice::from_raw_parts(options, 2) };
    let outputs_slice = unsafe { std::slice::from_raw_parts_mut(outputs as *mut *mut f64, 3) };

    let input = unsafe { std::slice::from_raw_parts(*inputs_slice.get_unchecked(0), size as usize) };
    let lower = unsafe { std::slice::from_raw_parts_mut(*outputs_slice.get_unchecked_mut(0), size as usize) };
    let middle = unsafe { std::slice::from_raw_parts_mut(*outputs_slice.get_unchecked_mut(1), size as usize) };
    let upper = unsafe { std::slice::from_raw_parts_mut(*outputs_slice.get_unchecked_mut(2), size as usize) };

    let period = options_slice[0] as i32;
    let stddev = options_slice[1];
    let scale = 1.0 / period as f64;

    if period < 1 {
        return 1;
    }
    if size <= ti_bbands_start(options) {
        return 0;
    }

    let mut sum = 0.0;
    let mut sum2 = 0.0;

    for i in 0..period {
        sum += input[i as usize];
        sum2 += input[i as usize] * input[i as usize];
    }

    let mut sd = (sum2 * scale - sum * scale * (sum * scale)).sqrt();
    middle[0] = sum * scale;
    lower[0] = middle[0] - stddev * sd;
    upper[0] = middle[0] + stddev * sd;

    for i in period..size {
        sum += input[i as usize];
        sum2 += input[i as usize] * input[i as usize];
        sum -= input[(i - period) as usize];
        sum2 -= input[(i - period) as usize] * input[(i - period) as usize];
        sd = (sum2 * scale - sum * scale * (sum * scale)).sqrt();
        middle[(i - period + 1) as usize] = sum * scale;
        upper[(i - period + 1) as usize] = middle[(i - period + 1) as usize] + stddev * sd;
        lower[(i - period + 1) as usize] = middle[(i - period + 1) as usize] - stddev * sd;
    }

    debug_assert!(
        lower.len() as i32 == size - ti_bbands_start(options),
        "lower - outputs[0] == size - ti_bbands_start(options)"
    );
    debug_assert!(
        middle.len() as i32 == size - ti_bbands_start(options),
        "middle - outputs[1] == size - ti_bbands_start(options)"
    );
    debug_assert!(
        upper.len() as i32 == size - ti_bbands_start(options),
        "upper - outputs[2] == size - ti_bbands_start(options)"
    );

    0
}
