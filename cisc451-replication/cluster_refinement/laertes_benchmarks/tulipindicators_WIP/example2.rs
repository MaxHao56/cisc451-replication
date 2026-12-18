
extern "C" {
    
    
    
    fn printf(_: *const std::os::raw::c_char, _: ...) -> std::os::raw::c_int;
}
pub use crate::indicators_index::ti_indicators;
pub type ti_indicator_start_function
    =
    Option<unsafe extern "C" fn(_: *const std::os::raw::c_double) -> std::os::raw::c_int>;
pub type ti_indicator_function
    =
    Option<unsafe extern "C" fn(_: std::os::raw::c_int,
                                _: *const *const std::os::raw::c_double,
                                _: *const std::os::raw::c_double,
                                _: *const *mut std::os::raw::c_double)
               -> std::os::raw::c_int>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ti_indicator_info {
    pub name: *mut std::os::raw::c_char,
    pub full_name: *mut std::os::raw::c_char,
    pub start: ti_indicator_start_function,
    pub indicator: ti_indicator_function,
    pub type_0: std::os::raw::c_int,
    pub inputs: std::os::raw::c_int,
    pub options: std::os::raw::c_int,
    pub outputs: std::os::raw::c_int,
    pub input_names: [*mut std::os::raw::c_char; 10],
    pub option_names: [*mut std::os::raw::c_char; 10],
    pub output_names: [*mut std::os::raw::c_char; 10],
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
use std::ffi::CStr;

unsafe fn main_0() -> i32 {
    println!("This program is an example of looping through");
    println!("each of the available indicators.\n");

    /* Set info to first indicators in array. */
    let mut info: *const ti_indicator_info = ti_indicators.as_mut_ptr();
    /* The last item is all zeros, so we'll stop when we get there. */
    while !(*info).name.is_null() {
        let mut i: i32 = 0;
        println!(
            "{} ({}) has type {} with: {} inputs, {} options, {} outputs.",
            CStr::from_ptr((*info).name).to_string_lossy(),
            CStr::from_ptr((*info).full_name).to_string_lossy(),
            (*info).type_0,
            (*info).inputs,
            (*info).options,
            (*info).outputs
        );
        print!("   inputs: ");
        i = 0;
        while i < (*info).inputs {
            print!(
                "{}{}",
                if i != 0 { ", " } else { "" },
                CStr::from_ptr((*info).input_names[i as usize]).to_string_lossy()
            );
            i += 1;
        }
        println!();
        print!("   options: ");
        i = 0;
        while i < (*info).options {
            print!(
                "{}{}",
                if i != 0 { ", " } else { "" },
                CStr::from_ptr((*info).option_names[i as usize]).to_string_lossy()
            );
            i += 1;
        }
        println!();
        print!("   outputs: ");
        i = 0;
        while i < (*info).outputs {
            print!(
                "{}{}",
                if i != 0 { ", " } else { "" },
                CStr::from_ptr((*info).output_names[i as usize]).to_string_lossy()
            );
            i += 1;
        }
        println!();
        /* Next indicator. */
        println!();
        info = info.offset(1);
    }
    0
}
pub fn main() { unsafe { ::std::process::exit(main_0() as i32) } }
/* To use this indicator, call the start function like:
         * info->start(options);
         * and then call the actual indicator function like:
         * info->indicator(size, inputs, options, outputs);
         */
