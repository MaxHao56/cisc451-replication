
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
pub unsafe extern "C" fn ti_dm_start(mut options: *const f64) -> i32 {
    (*options.offset(0)) as i32 - 1
}
#[no_mangle]
pub unsafe extern "C" fn ti_dm(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    let high: *const f64 = *inputs.offset(0);
    let low: *const f64 = *inputs.offset(1);
    let period: i32 = (*options.offset(0)) as i32;
    let mut plus_dm: *mut f64 = *outputs.offset(0);
    let mut minus_dm: *mut f64 = *outputs.offset(1);

    if period < 1 {
        return 1;
    }
    if size <= ti_dm_start(options) {
        return 0;
    }

    let per = (period as f64 - 1.0) / period as f64;
    let mut dmup = 0.0;
    let mut dmdown = 0.0;

    let mut i = 1;
    while i < period {
        let mut dp = 0.0;
        let mut dm = 0.0;
        dp = *high.offset(i as isize) - *high.offset((i - 1) as isize);
        dm = *low.offset((i - 1) as isize) - *low.offset(i as isize);

        if dp < 0.0 {
            dp = 0.0;
        } else if dp > dm {
            dm = 0.0;
        }

        if dm < 0.0 {
            dm = 0.0;
        } else if dm > dp {
            dp = 0.0;
        }

        dmup += dp;
        dmdown += dm;
        i += 1;
    }

    *plus_dm = dmup;
    plus_dm = plus_dm.offset(1);
    *minus_dm = dmdown;
    minus_dm = minus_dm.offset(1);

    i = period;
    while i < size {
        let mut dp = 0.0;
        let mut dm = 0.0;
        dp = *high.offset(i as isize) - *high.offset((i - 1) as isize);
        dm = *low.offset((i - 1) as isize) - *low.offset(i as isize);

        if dp < 0.0 {
            dp = 0.0;
        } else if dp > dm {
            dm = 0.0;
        }

        if dm < 0.0 {
            dm = 0.0;
        } else if dm > dp {
            dp = 0.0;
        }

        dmup = dmup * per + dp;
        dmdown = dmdown * per + dm;

        *plus_dm = dmup;
        plus_dm = plus_dm.offset(1);
        *minus_dm = dmdown;
        minus_dm = minus_dm.offset(1);
        i += 1;
    }

    if plus_dm.offset_from(*outputs.offset(0)) != (size - ti_dm_start(options)) as isize {
        __assert_rtn(
            b"ti_dm\x00".as_ptr() as *const i8,
            b"indicators/dm.c\x00".as_ptr() as *const i8,
            77,
            b"plus_dm - outputs[0] == size - ti_dm_start(options)\x00".as_ptr() as *const i8,
        );
    }
    if minus_dm.offset_from(*outputs.offset(1)) != (size - ti_dm_start(options)) as isize {
        __assert_rtn(
            b"ti_dm\x00".as_ptr() as *const i8,
            b"indicators/dm.c\x00".as_ptr() as *const i8,
            78,
            b"minus_dm - outputs[1] == size - ti_dm_start(options)\x00".as_ptr() as *const i8,
        );
    }

    0
}
