
extern "C" {
    
    fn log10(_: std::os::raw::c_double) -> std::os::raw::c_double;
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
pub extern "C" fn ti_log10(
    mut size: i32,
    mut inputs: *const *const f64,
    mut options: *const f64,
    mut outputs: *const *mut f64,
) -> i32 {
    unsafe {
        let mut in1: *const f64 = *inputs.offset(0);
        let mut output: *mut f64 = *outputs.offset(0);
        let mut i: i32 = 0;
        i = 0;
        while i < size {
            *output.offset(i as isize) = log10(*in1.offset(i as isize));
            i += 1;
        }
        return 0;
    }
}
#[no_mangle]
pub extern "C" fn ti_log10_start(options: *const f64) -> i32 {
    0
}
