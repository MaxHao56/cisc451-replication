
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
pub unsafe extern "C" fn ti_tsf_start(mut options: *const f64) -> i32 {
    *options as i32 - 1
}
#[no_mangle]
pub unsafe extern "C" fn ti_tsf(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    let inputs_slice = unsafe { std::slice::from_raw_parts(inputs, 1) };
    let options_slice = unsafe { std::slice::from_raw_parts(options, 1) };
    let outputs_slice = unsafe { std::slice::from_raw_parts_mut(outputs as *mut *mut f64, 1) };

    let input = unsafe { std::slice::from_raw_parts(*inputs_slice.get_unchecked(0), size as usize) };
    let output = unsafe { std::slice::from_raw_parts_mut(*outputs_slice.get_unchecked_mut(0), size as usize) };

    let period = options_slice[0] as i32;

    if period < 1 {
        return 1;
    }
    if size <= ti_tsf_start(options) {
        return 0;
    }

    let mut x = 0.0;
    let mut x2 = 0.0;
    let mut y = 0.0;
    let mut xy = 0.0;
    let p = 1.0 / period as f64;

    for i in 0..period - 1 {
        x += (i + 1) as f64;
        x2 += ((i + 1) * (i + 1)) as f64;
        xy += input[i as usize] * (i + 1) as f64;
        y += input[i as usize];
    }

    x += period as f64;
    x2 += (period * period) as f64;
    let bd = 1.0 / (period as f64 * x2 - x * x);

    for i in period - 1..size {
        xy += input[i as usize] * period as f64;
        y += input[i as usize];
        let b = (period as f64 * xy - x * y) * bd;
        let a = (y - b * x) * p;
        output[(i - period + 1) as usize] = a + b * (period + 1) as f64;
        xy -= y;
        y -= input[(i - period + 1) as usize];
    }

    debug_assert!(
        output.len() as i32 == size - ti_tsf_start(options),
        "output - outputs[0] == size - ti_tsf_start(options)"
    );

    0
}
