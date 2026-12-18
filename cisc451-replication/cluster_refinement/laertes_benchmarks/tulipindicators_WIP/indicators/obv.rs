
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
pub extern "C" fn ti_obv_start(options: *const f64) -> i32 {
    0
}
#[no_mangle]
pub extern "C" fn ti_obv(size: i32, inputs: *const *const f64, options: *const f64, outputs: *const *mut f64) -> i32 {
    unsafe {
        let close: *const f64 = *inputs.offset(0);
        let volume: *const f64 = *inputs.offset(1);
        let mut output: *mut f64 = *outputs.offset(0);
        let mut sum: f64 = 0.0;
        *output = sum;
        output = output.offset(1);
        let mut prev: f64 = *close.offset(0);
        let mut i: i32 = 1;
        while i < size {
            if *close.offset(i as isize) > prev {
                sum += *volume.offset(i as isize);
            } else if *close.offset(i as isize) < prev {
                sum -= *volume.offset(i as isize);
            }
            prev = *close.offset(i as isize);
            *output = sum;
            output = output.offset(1);
            i += 1;
        }
        0
    }
}
