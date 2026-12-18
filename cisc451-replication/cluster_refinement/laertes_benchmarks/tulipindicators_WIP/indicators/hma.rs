
extern "C" {
    
    fn sqrt(_: std::os::raw::c_double) -> std::os::raw::c_double;
    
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
pub extern "C" fn ti_hma_start(options: *const f64) -> i32 {
    unsafe {
        let period = *options.offset(0) as i32;
        let periodsqrt = sqrt(period as f64) as i32;
        period + periodsqrt - 2
    }
}
#[no_mangle]
pub extern "C" fn ti_hma(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    unsafe {
        let input = *inputs.offset(0);
        let period = *options.offset(0) as i32;
        let mut output = *outputs.offset(0);

        if period < 1 {
            return 1;
        }
        if size <= ti_hma_start(options) {
            return 0;
        }

        let period2 = period / 2;
        let periodsqrt = sqrt(period as f64) as i32;

        let weights = (period * (period + 1) / 2) as f64;
        let weights2 = (period2 * (period2 + 1) / 2) as f64;
        let weightssqrt = (periodsqrt * (periodsqrt + 1) / 2) as f64;

        let mut sum = 0.0;
        let mut weight_sum = 0.0;
        let mut sum2 = 0.0;
        let mut weight_sum2 = 0.0;
        let mut sumsqrt = 0.0;
        let mut weight_sumsqrt = 0.0;

        let mut i = 0;
        while i < period - 1 {
            weight_sum += *input.offset(i as isize) * (i + 1) as f64;
            sum += *input.offset(i as isize);
            if i >= period - period2 {
                weight_sum2 += *input.offset(i as isize) * (i + 1 - (period - period2)) as f64;
                sum2 += *input.offset(i as isize);
            }
            i += 1;
        }

        let mut buff = ti_buffer_new(periodsqrt);

        i = period - 1;
        while i < size {
            weight_sum += *input.offset(i as isize) * period as f64;
            sum += *input.offset(i as isize);
            weight_sum2 += *input.offset(i as isize) * period2 as f64;
            sum2 += *input.offset(i as isize);

            let wma = weight_sum / weights;
            let wma2 = weight_sum2 / weights2;
            let diff = 2.0 * wma2 - wma;

            weight_sumsqrt += diff * periodsqrt as f64;
            sumsqrt += diff;

            *(*buff).vals.as_mut_ptr().offset((*buff).index as isize) = diff;
            (*buff).index = (*buff).index + 1;
            if (*buff).index >= (*buff).size {
                (*buff).index = 0;
            }

            if i >= period - 1 + (periodsqrt - 1) {
                *output = weight_sumsqrt / weightssqrt;
                output = output.offset(1);
                sumsqrt -= *(*buff).vals.as_mut_ptr().offset((((*buff).index + (*buff).size - 1 + 1) % (*buff).size) as isize);
            } else {
                weight_sumsqrt -= sumsqrt;
            }

            weight_sum -= sum;
            sum -= *input.offset((i - period + 1) as isize);
            weight_sum2 -= sum2;
            sum2 -= *input.offset((i - period2 + 1) as isize);

            i += 1;
        }

        ti_buffer_free(buff);

        if output.offset_from(*outputs.offset(0)) != (size - ti_hma_start(options)) as isize {
            __assert_rtn(
                (b"ti_hma\x00").as_ptr() as *const i8,
                b"indicators/hma.c\x00" as *const u8 as *const i8,
                111,
                b"output - outputs[0] == size - ti_hma_start(options)\x00" as *const u8 as *const i8,
            );
        }

        0
    }
}
