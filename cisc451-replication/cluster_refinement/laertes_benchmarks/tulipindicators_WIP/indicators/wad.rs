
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
pub extern "C" fn ti_wad_start(options: *const f64) -> i32 {
    1
}
#[no_mangle]
pub extern "C" fn ti_wad(size: i32, inputs: *const *const f64, options: *const f64, outputs: *const *mut f64) -> i32 {
    unsafe {
        let high: *const f64 = *inputs.offset(0);
        let low: *const f64 = *inputs.offset(1);
        let close: *const f64 = *inputs.offset(2);

        if size <= ti_wad_start(options) {
            return 0;
        }

        let mut output: *mut f64 = *outputs.offset(0);
        let mut sum: f64 = 0.0;
        let mut yc: f64 = *close.offset(0);

        for i in 1..size {
            let c: f64 = *close.offset(i as isize);

            if c > yc {
                sum += c - if yc < *low.offset(i as isize) { yc } else { *low.offset(i as isize) };
            } else if c < yc {
                sum += c - if yc > *high.offset(i as isize) { yc } else { *high.offset(i as isize) };
            }

            *output = sum;
            output = output.offset(1);
            yc = *close.offset(i as isize);
        }

        if output.offset_from(*outputs.offset(0)) as i64 != (size - ti_wad_start(options)) as i64 {
            __assert_rtn(
                (b"ti_wad\x00" as *const u8).cast(),
                (b"indicators/wad.c\x00" as *const u8).cast(),
                66,
                (b"output - outputs[0] == size - ti_wad_start(options)\x00" as *const u8).cast(),
            );
        }

        0
    }
}
