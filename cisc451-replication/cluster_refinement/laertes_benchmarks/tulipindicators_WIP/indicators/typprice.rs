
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
pub unsafe extern "C" fn ti_typprice_start(options: *const f64) -> i32 {
    0
}
#[no_mangle]
pub unsafe extern "C" fn ti_typprice(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    let inputs = unsafe { std::slice::from_raw_parts(inputs, 3) };
    let outputs = unsafe { std::slice::from_raw_parts(outputs, 1) };

    let high = unsafe { *inputs.get_unchecked(0) };
    let low = unsafe { *inputs.get_unchecked(1) };
    let close = unsafe { *inputs.get_unchecked(2) };
    let output = unsafe { *outputs.get_unchecked(0) };

    let mut i = 0;
    while i < size {
        unsafe {
            *output.offset(i as isize) =
                (*high.offset(i as isize) + *low.offset(i as isize) + *close.offset(i as isize)) * (1.0 / 3.0);
        }
        i += 1;
    }

    0
}
