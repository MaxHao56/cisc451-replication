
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
pub extern "C" fn ti_roc_start(options: *const f64) -> i32 {
    unsafe { *options.offset(0) as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn ti_roc(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    let input = *inputs.offset(0);
    let period = *options.offset(0) as i32;
    let mut output = *outputs.offset(0);

    if period < 1 {
        return 1;
    }
    if size <= ti_roc_start(options) {
        return 0;
    }

    let mut i = period;
    while i < size {
        *output = (*input.offset(i as isize) - *input.offset((i - period) as isize))
            / *input.offset((i - period) as isize);
        output = output.offset(1);
        i += 1;
    }

    if output.offset_from(*outputs.offset(0)) != (size - ti_roc_start(options)) as isize {
        __assert_rtn(
            b"ti_roc\x00".as_ptr() as *const i8,
            b"indicators/roc.c\x00".as_ptr() as *const i8,
            46,
            b"output - outputs[0] == size - ti_roc_start(options)\x00".as_ptr() as *const i8,
        );
    }

    0
}
