
extern "C" {
    
    fn __assert_rtn(_: *const std::os::raw::c_char, _: *const std::os::raw::c_char,
                    _: std::os::raw::c_int, _: *const std::os::raw::c_char) -> !;
    
    fn malloc(_: std::os::raw::c_ulong) -> *mut std::os::raw::c_void;
    
    
    
    
    
    fn printf(_: *const std::os::raw::c_char, _: ...) -> std::os::raw::c_int;
}
pub use crate::indicators::sma::ti_sma;
pub use crate::indicators::sma::ti_sma_start;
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
pub fn print_array(p: &[f64], size: i32) {
    for i in 0..size {
        if i != 0 {
            unsafe { printf(b", \x00" as *const u8 as *const i8) };
        }
        unsafe { printf(b"%.1f\x00" as *const u8 as *const i8, *p.get_unchecked(i as usize)) };
    }
    unsafe { printf(b"\n\x00" as *const u8 as *const i8) };
}
fn main_0() -> i32 {
    let data_in: [f64; 10] = [5.0, 8.0, 12.0, 11.0, 9.0, 8.0, 7.0, 10.0, 11.0, 13.0];
    let input_length: i32 = data_in.len() as i32;
    unsafe {
        printf(
            b"We have %d bars of input data.\n\x00" as *const u8 as *const i8,
            input_length,
        )
    };
    print_array(&data_in, input_length);
    let options: [f64; 1] = [3.0];
    unsafe { printf(b"Our option array is: \x00" as *const u8 as *const i8) };
    print_array(&options, options.len() as i32);
    let start: i32 = unsafe { ti_sma_start(options.as_ptr()) };
    unsafe { printf(b"The start amount is: %d\n\x00" as *const u8 as *const i8, start) };
    let output_length: i32 = input_length - start;
    let data_out_ptr = unsafe { malloc((output_length as usize * std::mem::size_of::<f64>()) as u64) as *mut f64 };
    
    if data_out_ptr.is_null() {
        unsafe {
            __assert_rtn(
                (b"main\x00" as *const u8).cast(),
                (b"example1.c\x00" as *const u8).cast(),
                56,
                (b"data_out != 0\x00" as *const u8).cast(),
            )
        };
    }

    unsafe {
        printf(
            b"The output length is: %d\n\x00" as *const u8 as *const i8,
            output_length,
        )
    };

    let mut all_inputs: [*const f64; 1] = [data_in.as_ptr()];
    let mut all_outputs: [*mut f64; 1] = [data_out_ptr];

    let error: i32 = unsafe {
        ti_sma(
            input_length,
            all_inputs.as_mut_ptr(),
            options.as_ptr(),
            all_outputs.as_mut_ptr(),
        )
    };

    if error != 0 {
        unsafe {
            __assert_rtn(
                (b"main\x00" as *const u8).cast(),
                (b"example1.c\x00" as *const u8).cast(),
                62,
                (b"error == TI_OKAY\x00" as *const u8).cast(),
            )
        };
    }

    unsafe { printf(b"The output data is: \x00" as *const u8 as *const i8) };
    let data_out = unsafe { std::slice::from_raw_parts(data_out_ptr, output_length as usize) };
    print_array(data_out, output_length);
    0
}
pub fn main() {
    std::process::exit(main_0());
}
