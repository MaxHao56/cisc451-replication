
extern "C" {
    
    fn __assert_rtn(_: *const std::os::raw::c_char, _: *const std::os::raw::c_char,
                    _: std::os::raw::c_int, _: *const std::os::raw::c_char) -> !;
    
    
    
    
}
pub use crate::utils::buffer::ti_buffer_free;
pub use crate::utils::buffer::ti_buffer_new;
// #[derive(Copy, Clone)]

pub type ti_buffer = crate::indicators::cci::ti_buffer;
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
pub unsafe extern "C" fn ti_cvi_start(mut options: *const std::os::raw::c_double)
 -> std::os::raw::c_int {
    let n: std::os::raw::c_int =
        *options.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int;
    return n * 2 as std::os::raw::c_int - 1 as std::os::raw::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ti_cvi(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    let high = unsafe { *inputs.offset(0) };
    let low = unsafe { *inputs.offset(1) };
    let period = unsafe { *options.offset(0) as i32 };

    let mut output = unsafe { *outputs.offset(0) };

    if period < 1 {
        return 1;
    }
    if size <= ti_cvi_start(options) {
        return 0;
    }

    let per = 2.0 / (period as f64 + 1.0);
    let mut lag = ti_buffer_new(period);
    let mut val = unsafe { *high.offset(0) - *low.offset(0) };

    for i in 1..(period * 2 - 1) {
        val = unsafe { (*high.offset(i as isize) - *low.offset(i as isize) - val) * per + val };
        unsafe {
            *(*lag).vals.as_mut_ptr().offset((*lag).index as isize) = val;
            (*lag).index += 1;
            if (*lag).index >= (*lag).size {
                (*lag).index = 0;
            }
        }
    }

    for i in (period * 2 - 1)..size {
        val = unsafe { (*high.offset(i as isize) - *low.offset(i as isize) - val) * per + val };
        let old = unsafe { *(*lag).vals.as_mut_ptr().offset((*lag).index as isize) };
        unsafe {
            *output = 100.0 * (val - old) / old;
            output = output.offset(1);
            *(*lag).vals.as_mut_ptr().offset((*lag).index as isize) = val;
            (*lag).index += 1;
            if (*lag).index >= (*lag).size {
                (*lag).index = 0;
            }
        }
    }

    ti_buffer_free(lag);

    if unsafe { output.offset_from(*outputs.offset(0)) } != (size - ti_cvi_start(options)) as isize {
        assert!(false, "output - outputs[0] == size - ti_cvi_start(options)");
    }

    0
}
