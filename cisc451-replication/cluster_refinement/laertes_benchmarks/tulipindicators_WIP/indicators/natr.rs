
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
pub unsafe extern "C" fn ti_natr_start(options: *const f64) -> i32 {
    (*options as i32) - 1
}
#[no_mangle]
pub unsafe extern "C" fn ti_natr(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    let inputs = unsafe { std::slice::from_raw_parts(inputs, 3) };
    let options = unsafe { std::slice::from_raw_parts(options, 1) };
    let outputs = unsafe { std::slice::from_raw_parts(outputs, 1) };

    let high = unsafe { *inputs.get_unchecked(0) };
    let low = unsafe { *inputs.get_unchecked(1) };
    let close = unsafe { *inputs.get_unchecked(2) };
    let period = options[0] as i32;
    let output = unsafe { *outputs.get_unchecked(0) };

    if period < 1 {
        return 1;
    }
    if size <= ti_natr_start(options.as_ptr()) {
        return 0;
    }

    let per = 1.0 / period as f64;
    let mut sum = 0.0;
    let mut truerange = 0.0;

    unsafe {
        sum += *high.offset(0) - *low.offset(0);
    }

    let mut i = 1;
    while i < period {
        unsafe {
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
            truerange = v;
            sum += truerange;
        }
        i += 1;
    }

    let mut val = sum / period as f64;

    unsafe {
        *output.offset(0) = 100.0 * val / *close.offset((period - 1) as isize);
    }

    let mut i = period;
    while i < size {
        unsafe {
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
            truerange = v;
            val = (truerange - val) * per + val;
            *output.offset((i - ti_natr_start(options.as_ptr())) as isize) = 100.0 * val / *close.offset(i as isize);
        }
        i += 1;
    }

    if unsafe { output.offset_from(*outputs.get_unchecked(0)) } != (size - ti_natr_start(options.as_ptr())) as isize {
        assert!(false, "output - outputs[0] == size - ti_natr_start(options)");
    }

    0
}
