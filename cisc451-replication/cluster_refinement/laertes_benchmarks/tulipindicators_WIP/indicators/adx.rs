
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
pub unsafe extern "C" fn ti_adx_start(options: *const f64) -> i32 {
    (*(options.offset(0 as isize)) as i32 - 1) * 2
}
#[no_mangle]
pub unsafe extern "C" fn ti_adx(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    let high: *const f64 = *inputs.offset(0);
    let low: *const f64 = *inputs.offset(1);
    let close: *const f64 = *inputs.offset(2);
    let period: i32 = *options.offset(0) as i32;
    let mut output: *mut f64 = *outputs.offset(0);

    if period < 2 {
        return 1;
    }
    if size <= ti_adx_start(options) {
        return 0;
    }

    let per: f64 = (period as f64 - 1.0) / period as f64;
    let invper: f64 = 1.0 / period as f64;
    let mut atr: f64 = 0.0;
    let mut dmup: f64 = 0.0;
    let mut dmdown: f64 = 0.0;
    let mut i: i32 = 1;

    while i < period {
        let mut truerange: f64 = 0.0;
        let l: f64 = *low.offset(i as isize);
        let h: f64 = *high.offset(i as isize);
        let c: f64 = *close.offset((i - 1) as isize);
        let ych: f64 = fabs(h - c);
        let ycl: f64 = fabs(l - c);
        let mut v: f64 = h - l;
        if ych > v {
            v = ych;
        }
        if ycl > v {
            v = ycl;
        }
        truerange = v;
        atr += truerange;

        let mut dp: f64 = 0.0;
        let mut dm: f64 = 0.0;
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

    let mut adx: f64 = 0.0;
    let mut di_up: f64 = dmup / atr;
    let mut di_down: f64 = dmdown / atr;
    let mut dm_diff: f64 = fabs(di_up - di_down);
    let mut dm_sum: f64 = di_up + di_down;
    let mut dx: f64 = dm_diff / dm_sum * 100.0;
    adx += dx;

    i = period;
    while i < size {
        let mut truerange_0: f64 = 0.0;
        let l_0: f64 = *low.offset(i as isize);
        let h_0: f64 = *high.offset(i as isize);
        let c_0: f64 = *close.offset((i - 1) as isize);
        let ych_0: f64 = fabs(h_0 - c_0);
        let ycl_0: f64 = fabs(l_0 - c_0);
        let mut v_0: f64 = h_0 - l_0;
        if ych_0 > v_0 {
            v_0 = ych_0;
        }
        if ycl_0 > v_0 {
            v_0 = ycl_0;
        }
        truerange_0 = v_0;
        atr = atr * per + truerange_0;

        let mut dp_0: f64 = 0.0;
        let mut dm_0: f64 = 0.0;
        dp_0 = *high.offset(i as isize) - *high.offset((i - 1) as isize);
        dm_0 = *low.offset((i - 1) as isize) - *low.offset(i as isize);

        if dp_0 < 0.0 {
            dp_0 = 0.0;
        } else if dp_0 > dm_0 {
            dm_0 = 0.0;
        }
        if dm_0 < 0.0 {
            dm_0 = 0.0;
        } else if dm_0 > dp_0 {
            dp_0 = 0.0;
        }

        dmup = dmup * per + dp_0;
        dmdown = dmdown * per + dm_0;

        let mut di_up_0: f64 = dmup / atr;
        let mut di_down_0: f64 = dmdown / atr;
        let mut dm_diff_0: f64 = fabs(di_up_0 - di_down_0);
        let mut dm_sum_0: f64 = di_up_0 + di_down_0;
        let mut dx_0: f64 = dm_diff_0 / dm_sum_0 * 100.0;

        if i - period < period - 2 {
            adx += dx_0;
        } else if i - period == period - 2 {
            adx += dx_0;
            *output = adx * invper;
            output = output.offset(1);
        } else {
            adx = adx * per + dx_0;
            *output = adx * invper;
            output = output.offset(1);
        }
        i += 1;
    }

    assert!(output.offset_from(*outputs.offset(0)) == (size - ti_adx_start(options)) as isize);

    0
}
