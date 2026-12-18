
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
pub extern "C" fn ti_ppo_start(options: *const f64) -> i32 {
    1
}
#[no_mangle]
pub unsafe extern "C" fn ti_ppo(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    let input = *inputs.offset(0);
    let mut ppo = *outputs.offset(0);
    let short_period = *options.offset(0) as i32;
    let long_period = *options.offset(1) as i32;

    if short_period < 1 {
        return 1;
    }
    if long_period < 2 {
        return 1;
    }
    if long_period < short_period {
        return 1;
    }
    if size <= ti_ppo_start(options) {
        return 0;
    }

    let short_per = 2.0 / (short_period as f64 + 1.0);
    let long_per = 2.0 / (long_period as f64 + 1.0);

    let mut short_ema = *input.offset(0);
    let mut long_ema = *input.offset(0);

    let mut i = 1;
    while i < size {
        short_ema = (*input.offset(i as isize) - short_ema) * short_per + short_ema;
        long_ema = (*input.offset(i as isize) - long_ema) * long_per + long_ema;
        let out = 100.0 * (short_ema - long_ema) / long_ema;

        *ppo = out;
        ppo = ppo.offset(1);
        i += 1;
    }

    if ppo.offset_from(*outputs.offset(0)) != (size - ti_ppo_start(options)) as isize {
        __assert_rtn(
            b"ti_ppo\x00".as_ptr() as *const i8,
            b"indicators/ppo.c\x00".as_ptr() as *const i8,
            63,
            b"ppo - outputs[0] == size - ti_ppo_start(options)\x00".as_ptr() as *const i8,
        );
    }

    0
}
