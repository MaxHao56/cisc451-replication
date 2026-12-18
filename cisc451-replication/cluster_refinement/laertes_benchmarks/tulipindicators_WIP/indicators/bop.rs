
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
pub extern "C" fn ti_bop_start(options: *const f64) -> i32 {
    0
}
#[no_mangle]
pub extern "C" fn ti_bop(size: i32, inputs: *const *const f64, options: *const f64, outputs: *const *mut f64) -> i32 {
    unsafe {
        let open = *inputs.offset(0) as *const f64;
        let high = *inputs.offset(1) as *const f64;
        let low = *inputs.offset(2) as *const f64;
        let close = *inputs.offset(3) as *const f64;
        let output = *outputs.offset(0) as *mut f64;

        for i in 0..size {
            let hl = *high.offset(i as isize) - *low.offset(i as isize);
            *output.offset(i as isize) = if hl <= 0.0 {
                0.0
            } else {
                (*close.offset(i as isize) - *open.offset(i as isize)) / hl
            };
        }
    }
    0
}
