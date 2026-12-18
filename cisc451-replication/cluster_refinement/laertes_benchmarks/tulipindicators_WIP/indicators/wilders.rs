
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
pub extern "C" fn ti_wilders_start(mut options: *const f64)
 -> i32 {
    unsafe {*options.offset(0 as i32 as isize) as i32 -
               1 as i32}
}
#[no_mangle]
pub extern "C" fn ti_wilders(mut size: i32,
                                    mut inputs: *const *const f64,
                                    mut options: *const f64,
                                    mut outputs: *const *mut f64)
 -> i32 {
    unsafe {
    let mut input: *const f64 =
        *inputs.offset(0 as i32 as isize);
    let period: i32 =
        *options.offset(0 as i32 as isize) as i32;
    let mut output: *mut f64 =
        *outputs.offset(0 as i32 as isize);
    if period < 1 as i32 { return 1 as i32 }
    if size <= ti_wilders_start(options) { return 0 as i32 }
    let per: f64 = 1.0f64 / period as f64;
    let mut sum: f64 = 0 as i32 as f64;
    let mut i: i32 = 0;
    i = 0 as i32;
    while i < period { sum += *input.offset(i as isize); i += 1 }
    let mut val: f64 = sum / period as f64;
    let fresh0 = output;
    output = output.offset(1);
    *fresh0 = val;
    i = period;
    while i < size {
        val = (*input.offset(i as isize) - val) * per + val;
        let fresh1 = output;
        output = output.offset(1);
        *fresh1 = val;
        i += 1
    }
    if !(output.offset_from(*outputs.offset(0 as i32 as
                                                         isize)) as
             i64 ==
             (size - ti_wilders_start(options)) as i64) as
           i32 as i64 != 0 {
        __assert_rtn((*::std::mem::transmute::<&[u8; 11],
                                               &[i8; 11]>(b"ti_wilders\x00")).as_ptr(),
                     b"indicators/wilders.c\x00" as *const u8 as
                         *const i8, 60 as i32,
                     b"output - outputs[0] == size - ti_wilders_start(options)\x00"
                         as *const u8 as *const i8);
    } else { };
    return 0 as i32;
    }
}
