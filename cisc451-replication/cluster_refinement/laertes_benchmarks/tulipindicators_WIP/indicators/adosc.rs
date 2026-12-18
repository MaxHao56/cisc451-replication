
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
pub unsafe extern "C" fn ti_adosc_start(mut options: *const std::os::raw::c_double)
 -> std::os::raw::c_int {
    return *options.offset(1 as std::os::raw::c_int as isize) as std::os::raw::c_int -
               1 as std::os::raw::c_int;
}
#[no_mangle]
pub extern "C" fn ti_adosc(
    mut size: i32,
    mut inputs: *const *const f64,
    mut options: *const f64,
    mut outputs: *const *mut f64,
) -> i32 {
    unsafe {
        let mut high: *const f64 = *inputs.offset(0);
        let mut low: *const f64 = *inputs.offset(1);
        let mut close: *const f64 = *inputs.offset(2);
        let mut volume: *const f64 = *inputs.offset(3);
        let short_period: i32 = *options.offset(0) as i32;
        let long_period: i32 = *options.offset(1) as i32;
        let start: i32 = long_period - 1;
        if short_period < 1 {
            return 1;
        }
        if long_period < short_period {
            return 1;
        }
        if size <= ti_adosc_start(options) {
            return 0;
        }
        let short_per: f64 = 2 as i32 as f64 / (short_period as f64 + 1 as i32 as f64);
        let long_per: f64 = 2 as i32 as f64 / (long_period as f64 + 1 as i32 as f64);
        let mut output: *mut f64 = *outputs.offset(0);
        let mut sum: f64 = 0 as i32 as f64;
        let mut short_ema: f64 = 0 as i32 as f64;
        let mut long_ema: f64 = 0 as i32 as f64;
        let mut i: i32 = 0;
        i = 0;
        while i < size {
            let hl: f64 = *high.offset(i as isize) - *low.offset(i as isize);
            if hl != 0.0f64 {
                sum += (*close.offset(i as isize) - *low.offset(i as isize)
                    - *high.offset(i as isize)
                    + *close.offset(i as isize))
                    / hl
                    * *volume.offset(i as isize);
            }
            if i == 0 {
                short_ema = sum;
                long_ema = sum;
            } else {
                short_ema = (sum - short_ema) * short_per + short_ema;
                long_ema = (sum - long_ema) * long_per + long_ema;
            }
            if i >= start {
                let fresh0 = output;
                output = output.offset(1);
                *fresh0 = short_ema - long_ema;
            }
            i += 1;
        }
        if !(output.offset_from(*outputs.offset(0)) as i64
            == (size - ti_adosc_start(options)) as i64) as i32 as i64
            != 0
        {
            __assert_rtn(
                (b"ti_adosc\x00").as_ptr() as *const i8,
                b"indicators/adosc.c\x00" as *const u8 as *const i8,
                73,
                b"output - outputs[0] == size - ti_adosc_start(options)\x00" as *const u8
                    as *const i8,
            );
        }
        return 0;
    }
}
