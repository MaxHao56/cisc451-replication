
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
pub unsafe extern "C" fn ti_mass_start(mut options: *const std::os::raw::c_double)
 -> std::os::raw::c_int {
    let mut sum_p: std::os::raw::c_int =
        *options.offset(0 as std::os::raw::c_int as isize) as std::os::raw::c_int -
            1 as std::os::raw::c_int;
    /* The ema uses a hard-coded period of 9.
     * (9-1)*2 = 16 */
    return 16 as std::os::raw::c_int + sum_p;
}
#[no_mangle]
pub unsafe extern "C" fn ti_mass(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    let high = *inputs.offset(0);
    let low = *inputs.offset(1);
    let period = *options.offset(0) as i32;
    let mut output = *outputs.offset(0);

    if period < 1 {
        return 1;
    }
    if size <= ti_mass_start(options) {
        return 0;
    }

    /*mass uses a hard-coded 9 period for the ema*/
    let per = 2.0 / (9.0 + 1.0);
    let per1 = 1.0 - per;

    /*Calculate EMA(h-l)*/
    let mut ema = *high.offset(0) - *low.offset(0);

    /*Calculate EMA(EMA(h-l))*/
    let mut ema2 = ema;
    let mut sum = ti_buffer_new(period);
    let mut i = 0;

    while i < size {
        let hl = *high.offset(i as isize) - *low.offset(i as isize);
        ema = ema * per1 + hl * per;
        if i == 8 {
            ema2 = ema;
        }
        if i >= 8 {
            ema2 = ema2 * per1 + ema * per;
            if i >= 16 {
                if (*sum).pushes >= (*sum).size {
                    (*sum).sum -= *(*sum).vals.as_mut_ptr().offset((*sum).index as isize);
                }
                (*sum).sum += ema / ema2;
                *(*sum).vals.as_mut_ptr().offset((*sum).index as isize) = ema / ema2;
                (*sum).pushes += 1;
                (*sum).index = (*sum).index + 1;
                if (*sum).index >= (*sum).size {
                    (*sum).index = 0;
                }
                if i >= 16 + period - 1 {
                    *output = (*sum).sum;
                    output = output.offset(1);
                }
            }
        }
        i += 1;
    }
    ti_buffer_free(sum);

    let diff = output.offset_from(*outputs.offset(0));
    if diff != (size - ti_mass_start(options)) as isize {
        __assert_rtn(
            (b"ti_mass\x00").as_ptr() as *const i8,
            b"indicators/mass.c\x00" as *const u8 as *const i8,
            80,
            b"output - outputs[0] == size - ti_mass_start(options)\x00" as *const u8 as *const i8,
        );
    }

    0
}
