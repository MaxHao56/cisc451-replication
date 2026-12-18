
extern "C" {
    
    fn floor(_: std::os::raw::c_double) -> std::os::raw::c_double;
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
pub extern "C" fn ti_floor(size: i32, inputs: *const *const f64, options: *const f64, outputs: *const *mut f64) -> i32 {
    let inputs_slice = unsafe {
        std::slice::from_raw_parts(inputs, 1)
            .iter()
            .map(|&ptr| std::slice::from_raw_parts(ptr, size as usize))
            .collect::<Vec<_>>()
    };
    let options_slice = unsafe { std::slice::from_raw_parts(options, 0) };
    let mut outputs_slices = unsafe {
        std::slice::from_raw_parts(outputs, 1)
            .iter()
            .map(|&ptr| std::slice::from_raw_parts_mut(ptr, size as usize))
            .collect::<Vec<_>>()
    };

    ti_floor_inner(size, &inputs_slice, options_slice, &mut outputs_slices)
}

fn ti_floor_inner(size: i32, inputs: &[&[f64]], options: &[f64], outputs: &mut [&mut [f64]]) -> i32 {
    let in1 = inputs[0];
    let output = &mut outputs[0];
    for i in 0..size {
        output[i as usize] = unsafe { floor(in1[i as usize]) };
    }
    0
}
#[no_mangle]
pub extern "C" fn ti_floor_start(options: *const f64) -> i32 {
    let options_slice = unsafe { std::slice::from_raw_parts(options, 0) };
    ti_floor_start_inner(options_slice)
}

fn ti_floor_start_inner(options: &[f64]) -> i32 {
    0
}
