
extern "C" {
    
    fn fabs(_: std::os::raw::c_double) -> std::os::raw::c_double;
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
pub extern "C" fn ti_tr_start(mut options: *const std::os::raw::c_double)
 -> std::os::raw::c_int {
    0
}
#[no_mangle]
pub extern "C" fn ti_tr(
    size: i32,
    inputs: *const *const f64,
    _options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    unsafe {
        let high = *inputs.offset(0);
        let low = *inputs.offset(1);
        let close = *inputs.offset(2);
        let output = *outputs.offset(0);

        let mut truerange: f64 = 0.0;
        *output.offset(0) = *high.offset(0) - *low.offset(0);

        for i in 1..size {
            let l = *low.offset(i as isize);
            let h = *high.offset(i as isize);
            let c = *close.offset((i - 1) as isize);
            let ych = (h - c).abs();
            let ycl = (l - c).abs();
            let mut v = h - l;
            if ych > v {
                v = ych;
            }
            if ycl > v {
                v = ycl;
            }
            truerange = v;
            *output.offset(i as isize) = truerange;
        }
    }
    0
}
