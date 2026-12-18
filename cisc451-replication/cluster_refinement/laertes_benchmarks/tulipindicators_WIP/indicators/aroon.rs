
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
pub extern "C" fn ti_aroon_start(options: *const f64) -> i32 {
    unsafe { *options.offset(0) as i32 }
}
#[no_mangle]
pub extern "C" fn ti_aroon(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    unsafe {
        let high: *const f64 = *inputs.offset(0);
        let low: *const f64 = *inputs.offset(1);
        let adown: *mut f64 = *outputs.offset(0);
        let aup: *mut f64 = *outputs.offset(1);
        let period: i32 = *options.offset(0) as i32;

        if period < 1 {
            return 1;
        }
        if size <= ti_aroon_start(options) {
            return 0;
        }

        let scale: f64 = 100.0 / period as f64;
        let mut trail: i32 = 0;
        let mut maxi: i32 = -1;
        let mut mini: i32 = -1;
        let mut max: f64 = *high.offset(0);
        let mut min: f64 = *low.offset(0);
        let mut bar: f64 = 0.0;
        let mut i: i32 = 0;
        let mut j: i32 = 0;

        i = period;
        while i < size {
            /* Maintain highest. */
            bar = *high.offset(i as isize);
            if maxi < trail {
                maxi = trail;
                max = *high.offset(maxi as isize);
                j = trail;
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
                j = trail;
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
            *adown.offset(i as isize - period as isize) =
                (period as f64 - (i - mini) as f64) * scale;
            *aup.offset(i as isize - period as isize) =
                (period as f64 - (i - maxi) as f64) * scale;
            i += 1;
            trail += 1;
        }

        if adown.offset_from(*outputs.offset(0)) != (size - ti_aroon_start(options)) as isize {
            __assert_rtn(
                (*::std::mem::transmute::<&[u8; 9], &[std::os::raw::c_char; 9]>(b"ti_aroon\x00"))
                    .as_ptr(),
                b"indicators/aroon.c\x00" as *const u8 as *const std::os::raw::c_char,
                96,
                b"adown - outputs[0] == size - ti_aroon_start(options)\x00" as *const u8
                    as *const std::os::raw::c_char,
            );
        }
        if aup.offset_from(*outputs.offset(1)) != (size - ti_aroon_start(options)) as isize {
            __assert_rtn(
                (*::std::mem::transmute::<&[u8; 9], &[std::os::raw::c_char; 9]>(b"ti_aroon\x00"))
                    .as_ptr(),
                b"indicators/aroon.c\x00" as *const u8 as *const std::os::raw::c_char,
                97,
                b"aup - outputs[1] == size - ti_aroon_start(options)\x00" as *const u8
                    as *const std::os::raw::c_char,
            );
        }
        0
    }
}
