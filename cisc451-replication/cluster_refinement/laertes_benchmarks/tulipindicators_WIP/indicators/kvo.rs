
extern "C" {
    
    fn fabs(_: std::os::raw::c_double) -> std::os::raw::c_double;
    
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
pub extern "C" fn ti_kvo_start(options: *const f64) -> i32 {
    1
}
#[no_mangle]
pub extern "C" fn ti_kvo(size: i32, inputs: *const *const f64, options: *const f64, outputs: *const *mut f64) -> i32 {
    unsafe {
        let high = *inputs.offset(0) as *const f64;
        let low = *inputs.offset(1) as *const f64;
        let close = *inputs.offset(2) as *const f64;
        let volume = *inputs.offset(3) as *const f64;

        let short_period = *options.offset(0) as i32;
        let long_period = *options.offset(1) as i32;

        if short_period < 1 {
            return 1;
        }
        if long_period < short_period {
            return 1;
        }
        if size <= ti_kvo_start(options) {
            return 0;
        }

        let short_per = 2.0 / (short_period as f64 + 1.0);
        let long_per = 2.0 / (long_period as f64 + 1.0);

        let mut output = *outputs.offset(0) as *mut f64;
        let mut cm = 0.0;
        let mut prev_hlc = *high.offset(0) + *low.offset(0) + *close.offset(0);
        let mut trend = -1;
        let mut short_ema = 0.0;
        let mut long_ema = 0.0;

        for i in 1..size {
            let hlc = *high.offset(i as isize) + *low.offset(i as isize) + *close.offset(i as isize);
            let dm = *high.offset(i as isize) - *low.offset(i as isize);

            if hlc > prev_hlc && trend != 1 {
                trend = 1;
                cm = *high.offset((i - 1) as isize) - *low.offset((i - 1) as isize);
            } else if hlc < prev_hlc && trend != 0 {
                trend = 0;
                cm = *high.offset((i - 1) as isize) - *low.offset((i - 1) as isize);
            }

            cm += dm;

            let vf = *volume.offset(i as isize) *
                     f64::abs(dm / cm * 2.0 - 1.0) *
                     100.0 *
                     if trend != 0 { 1.0 } else { -1.0 };

            if i == 1 {
                short_ema = vf;
                long_ema = vf;
            } else {
                short_ema = (vf - short_ema) * short_per + short_ema;
                long_ema = (vf - long_ema) * long_per + long_ema;
            }

            *output = short_ema - long_ema;
            output = output.offset(1);
            prev_hlc = hlc;
        }

        if output.offset_from(*outputs.offset(0)) != (size - ti_kvo_start(options)) as isize {
            __assert_rtn(
                (b"ti_kvo\x00").as_ptr() as *const i8,
                b"indicators/kvo.c\x00" as *const u8 as *const i8,
                88,
                b"output - outputs[0] == size - ti_kvo_start(options)\x00" as *const u8 as *const i8,
            );
        }

        0
    }
}
