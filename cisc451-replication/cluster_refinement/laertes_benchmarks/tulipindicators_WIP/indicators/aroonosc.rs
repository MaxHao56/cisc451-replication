
extern "C" {
    
    fn __assert_rtn(_: *const std::os::raw::c_char, _: *const std::os::raw::c_char,
                    _: std::os::raw::c_int, _: *const std::os::raw::c_char) -> !;
    
    
}
pub use crate::indicators::aroon::ti_aroon_start;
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
pub unsafe extern "C" fn ti_aroonosc_start(options: *const f64) -> i32 {
    *options as i32
}
#[no_mangle]
pub unsafe extern "C" fn ti_aroonosc(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    let high = *inputs.offset(0);
    let low = *inputs.offset(1);
    let output = *outputs.offset(0);
    let period = *options as i32;

    if period < 1 {
        return 1;
    }
    if size <= ti_aroonosc_start(options) {
        return 0;
    }

    let scale = 100.0 / period as f64;
    let mut trail = 0;
    let mut maxi = -1;
    let mut mini = -1;
    let mut max = *high.offset(0);
    let mut min = *low.offset(0);

    let mut i = period;
    while i < size {
        /* Maintain highest. */
        let mut bar = *high.offset(i as isize);
        if maxi < trail {
            maxi = trail;
            max = *high.offset(maxi as isize);
            let mut j = trail;
            loop {
                j += 1;
                if !(j <= i) {
                    break;
                }
                bar = *high.offset(j as isize);
                if bar >= max {
                    max = bar;
                    maxi = j;
                }
            }
        } else if bar >= max {
            maxi = i;
            max = bar;
        }
        /* Maintain lowest. */
        bar = *low.offset(i as isize);
        if mini < trail {
            mini = trail;
            min = *low.offset(mini as isize);
            let mut j = trail;
            loop {
                j += 1;
                if !(j <= i) {
                    break;
                }
                bar = *low.offset(j as isize);
                if bar <= min {
                    min = bar;
                    mini = j;
                }
            }
        } else if bar <= min {
            mini = i;
            min = bar;
        }
        /* Calculate the indicator. */
        /*
            const TI_REAL adown = ((TI_REAL)period - (i-mini)) * scale;
            const TI_REAL aup = ((TI_REAL)period - (i-maxi)) * scale;
            *output = aup - adown
        That simplifies to:
            (maxi-mini) * scale
        */
        *output.offset((i - ti_aroonosc_start(options)) as isize) = (maxi - mini) as f64 * scale;
        i += 1;
        trail += 1;
    }

    0
}
