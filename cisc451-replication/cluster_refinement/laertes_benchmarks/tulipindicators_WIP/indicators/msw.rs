
extern "C" {
    
    fn atan(_: std::os::raw::c_double) -> std::os::raw::c_double;
    
    fn cos(_: std::os::raw::c_double) -> std::os::raw::c_double;
    
    fn sin(_: std::os::raw::c_double) -> std::os::raw::c_double;
    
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
pub extern "C" fn ti_msw_start(options: *const f64) -> i32 {
    unsafe { *options as i32 }
}
#[no_mangle]
pub extern "C" fn ti_msw(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    unsafe {
        let input = *inputs;
        let sine = *outputs;
        let lead = *outputs.offset(1);
        let period = *options as i32;

        if period < 1 {
            return 1;
        }
        let start_val = ti_msw_start(options);
        if size <= start_val {
            return 0;
        }

        let pi = 3.1415926f64;
        let tpi = 2.0 * pi;
        let mut weight: f64;
        let mut phase: f64;
        let mut rp: f64;
        let mut ip: f64;

        let start_index = start_val as usize;

        for i in period as usize..size as usize {
            rp = 0.0;
            ip = 0.0;

            for j in 0..period as usize {
                weight = *input.offset((i - j) as isize);
                rp = rp + cos(tpi * j as f64 / period as f64) * weight;
                ip = ip + sin(tpi * j as f64 / period as f64) * weight;
            }

            phase = if fabs(rp) > 0.001 {
                atan(ip / rp)
            } else {
                tpi / 2.0
                    * if ip < 0.0 {
                        -1.0
                    } else {
                        1.0
                    }
            };

            if rp < 0.0 {
                phase += pi;
            }
            phase += pi / 2.0;
            if phase < 0.0 {
                phase += tpi;
            }
            if phase > tpi {
                phase -= tpi;
            }

            *sine.offset((i - start_index) as isize) = sin(phase);
            *lead.offset((i - start_index) as isize) = sin(phase + pi / 4.0);
        }

        0
    }
}
