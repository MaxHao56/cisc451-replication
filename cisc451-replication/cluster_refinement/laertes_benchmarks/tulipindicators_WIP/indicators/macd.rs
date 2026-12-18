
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
pub unsafe extern "C" fn ti_macd_start(options: *const f64) -> i32 {
    /* NB we return data before signal is strictly valid. */
    let long_period: i32 = *options.offset(1) as i32;
    long_period - 1
}
#[no_mangle]
pub extern "C" fn ti_macd(
    mut size: i32,
    mut inputs: *const *const f64,
    mut options: *const f64,
    mut outputs: *const *mut f64,
) -> i32 {
    unsafe {
        let mut input: *const f64 = *inputs.offset(0);
        let mut macd: *mut f64 = *outputs.offset(0);
        let mut signal: *mut f64 = *outputs.offset(1);
        let mut hist: *mut f64 = *outputs.offset(2);
        let short_period: i32 = *options.offset(0) as i32;
        let long_period: i32 = *options.offset(1) as i32;
        let signal_period: i32 = *options.offset(2) as i32;

        if short_period < 1 {
            return 1;
        }
        if long_period < 2 {
            return 1;
        }
        if long_period < short_period {
            return 1;
        }
        if signal_period < 1 {
            return 1;
        }
        if size <= ti_macd_start(options) {
            return 0;
        }

        let mut short_per: f64 = 2.0 / (short_period as f64 + 1.0);
        let mut long_per: f64 = 2.0 / (long_period as f64 + 1.0);
        let mut signal_per: f64 = 2.0 / (signal_period as f64 + 1.0);

        if short_period == 12 && long_period == 26 {
            /* I don't like this, but it's what people expect. */
            short_per = 0.15;
            long_per = 0.075;
        }

        let mut short_ema: f64 = *input.offset(0);
        let mut long_ema: f64 = *input.offset(0);
        let mut signal_ema: f64 = 0.0;

        let mut i: i32 = 0;
        i = 1;
        while i < size {
            short_ema = (*input.offset(i as isize) - short_ema) * short_per + short_ema;
            long_ema = (*input.offset(i as isize) - long_ema) * long_per + long_ema;
            let out: f64 = short_ema - long_ema;

            if i == long_period - 1 {
                signal_ema = out;
            }

            if i >= long_period - 1 {
                signal_ema = (out - signal_ema) * signal_per + signal_ema;
                let fresh0 = macd;
                *fresh0 = out;
                let fresh1 = signal;
                *fresh1 = signal_ema;
                let fresh2 = hist;
                *fresh2 = out - signal_ema;
                macd = macd.offset(1);
                signal = signal.offset(1);
                hist = hist.offset(1);
            }
            i += 1;
        }

        if !(macd.offset_from(*outputs.offset(0)) as i64
            == (size - ti_macd_start(options)) as i64)
        {
            __assert_rtn(
                (*::std::mem::transmute::<&[u8; 8], &[std::os::raw::c_char; 8]>(b"ti_macd\x00"))
                    .as_ptr(),
                b"indicators/macd.c\x00" as *const u8 as *const std::os::raw::c_char,
                86,
                b"macd - outputs[0] == size - ti_macd_start(options)\x00" as *const u8
                    as *const std::os::raw::c_char,
            );
        }
        if !(signal.offset_from(*outputs.offset(1)) as i64
            == (size - ti_macd_start(options)) as i64)
        {
            __assert_rtn(
                (*::std::mem::transmute::<&[u8; 8], &[std::os::raw::c_char; 8]>(b"ti_macd\x00"))
                    .as_ptr(),
                b"indicators/macd.c\x00" as *const u8 as *const std::os::raw::c_char,
                87,
                b"signal - outputs[1] == size - ti_macd_start(options)\x00" as *const u8
                    as *const std::os::raw::c_char,
            );
        }
        if !(hist.offset_from(*outputs.offset(2)) as i64
            == (size - ti_macd_start(options)) as i64)
        {
            __assert_rtn(
                (*::std::mem::transmute::<&[u8; 8], &[std::os::raw::c_char; 8]>(b"ti_macd\x00"))
                    .as_ptr(),
                b"indicators/macd.c\x00" as *const u8 as *const std::os::raw::c_char,
                88,
                b"hist - outputs[2] == size - ti_macd_start(options)\x00" as *const u8
                    as *const std::os::raw::c_char,
            );
        }
    }
    0
}
