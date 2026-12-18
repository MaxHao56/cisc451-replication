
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
pub unsafe extern "C" fn ti_psar_start(options: *const f64) -> i32 {
    1
}
#[no_mangle]
pub unsafe extern "C" fn ti_psar(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    let inputs_slice = unsafe { std::slice::from_raw_parts(inputs, 2) };
    let options_slice = unsafe { std::slice::from_raw_parts(options, 2) };
    let outputs_slice = unsafe { std::slice::from_raw_parts(outputs as *const *mut f64, 1) };

    let high = unsafe { std::slice::from_raw_parts(*inputs_slice.get_unchecked(0), size as usize) };
    let low = unsafe { std::slice::from_raw_parts(*inputs_slice.get_unchecked(1), size as usize) };
    let output = unsafe { std::slice::from_raw_parts_mut(*outputs_slice.get_unchecked(0), size as usize) };

    let accel_step = options_slice[0];
    let accel_max = options_slice[1];

    if accel_step <= 0.0 {
        return 1;
    }
    if accel_max <= accel_step {
        return 1;
    }
    if size < 2 {
        return 0;
    }

    // Try to choose if we start as short or long.
    // There is really no right answer here.
    let lng = if high[0] + low[0] <= high[1] + low[1] {
        1
    } else {
        0
    };

    let mut sar;
    let mut extreme;
    if lng != 0 {
        extreme = high[0];
        sar = low[0];
    } else {
        extreme = low[0];
        sar = high[0];
    }

    let mut accel = accel_step;

    for i in 1..size {
        sar = (extreme - sar) * accel + sar;

        if lng != 0 {
            if i >= 2 && sar > low[(i - 2) as usize] {
                sar = low[(i - 2) as usize];
            }
            if sar > low[(i - 1) as usize] {
                sar = low[(i - 1) as usize];
            }
            if accel < accel_max && high[i as usize] > extreme {
                accel += accel_step;
                if accel > accel_max {
                    accel = accel_max;
                }
            }
            if high[i as usize] > extreme {
                extreme = high[i as usize];
            }
        } else {
            if i >= 2 && sar < high[(i - 2) as usize] {
                sar = high[(i - 2) as usize];
            }
            if sar < high[(i - 1) as usize] {
                sar = high[(i - 1) as usize];
            }
            if accel < accel_max && low[i as usize] < extreme {
                accel += accel_step;
                if accel > accel_max {
                    accel = accel_max;
                }
            }
            if low[i as usize] < extreme {
                extreme = low[i as usize];
            }
        }

        output[i as usize] = sar;
    }

    assert_eq!(
        output.len() as i32,
        size - ti_psar_start(options),
        "output - outputs[0] == size - ti_psar_start(options)"
    );

    0
}
