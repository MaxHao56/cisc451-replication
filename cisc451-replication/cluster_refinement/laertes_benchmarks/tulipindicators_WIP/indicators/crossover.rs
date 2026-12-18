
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
pub extern "C" fn ti_crossover_start(options: *const f64) -> i32 {
    1
}
#[no_mangle]
pub extern "C" fn ti_crossover(size: i32, inputs: *const *const f64, options: *const f64, outputs: *const *mut f64) -> i32 {
    unsafe {
        let a: *const f64 = *inputs.offset(0);
        let b: *const f64 = *inputs.offset(1);
        let mut output: *mut f64 = *outputs.offset(0);

        for i in 1..size {
            *output = if *a.offset(i as isize) > *b.offset(i as isize) && *a.offset((i - 1) as isize) <= *b.offset((i - 1) as isize) {
                1.0
            } else {
                0.0
            };
            output = output.offset(1);
        }
    }
    0
}
