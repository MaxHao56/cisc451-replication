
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
pub extern "C" fn ti_di_start(options: *const f64) -> i32 {
    unsafe { (*options.offset(0) as i32) - 1 }
}
#[no_mangle]
pub extern "C" fn ti_di(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    unsafe {
        let high = *inputs.offset(0);
        let low = *inputs.offset(1);
        let close = *inputs.offset(2);
        let period = *options.offset(0) as i32;
        let plus_di = *outputs.offset(0);
        let minus_di = *outputs.offset(1);

        if period < 1 {
            return 1;
        }
        if size <= ti_di_start(options) {
            return 0;
        }

        let per = (period as f64 - 1.0) / period as f64;
        let mut atr = 0.0;
        let mut dmup = 0.0;
        let mut dmdown = 0.0;

        for i in 1..period {
            let i_usize = i as usize;
            let l = *low.offset(i as isize);
            let h = *high.offset(i as isize);
            let c = *close.offset((i - 1) as isize);
            let ych = f64::abs(h - c);
            let ycl = f64::abs(l - c);
            let mut v = h - l;
            if ych > v {
                v = ych;
            }
            if ycl > v {
                v = ycl;
            }
            let truerange = v;
            atr += truerange;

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
        }

        *plus_di.offset(0) = 100.0 * dmup / atr;
        *minus_di.offset(0) = 100.0 * dmdown / atr;

        for i in period..size {
            let i_usize = i as usize;
            let l = *low.offset(i as isize);
            let h = *high.offset(i as isize);
            let c = *close.offset((i - 1) as isize);
            let ych = f64::abs(h - c);
            let ycl = f64::abs(l - c);
            let mut v = h - l;
            if ych > v {
                v = ych;
            }
            if ycl > v {
                v = ycl;
            }
            let truerange = v;
            atr = atr * per + truerange;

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

            *plus_di.offset((i - ti_di_start(options)) as isize) = 100.0 * dmup / atr;
            *minus_di.offset((i - ti_di_start(options)) as isize) = 100.0 * dmdown / atr;
        }

        0
    }
}
