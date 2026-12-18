
extern "C" {
    
    fn fabs(_: std::os::raw::c_double) -> std::os::raw::c_double;
    
    fn pow(_: std::os::raw::c_double, _: std::os::raw::c_double) -> std::os::raw::c_double;
    
    fn __assert_rtn(_: *const std::os::raw::c_char, _: *const std::os::raw::c_char,
                    _: std::os::raw::c_int, _: *const std::os::raw::c_char) -> !;
    
    
    
    
    
    fn printf(_: *const std::os::raw::c_char, _: ...) -> std::os::raw::c_int;
}
pub use crate::indicators_index::ti_indicators;
pub use crate::indicators_index::ti_find_indicator;
pub type ti_indicator_start_function = crate::example2::ti_indicator_start_function;
pub type ti_indicator_function = crate::example2::ti_indicator_function;
// #[derive(Copy, Clone)]

pub type ti_indicator_info = crate::example2::ti_indicator_info;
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
pub static mut optionsd: [std::os::raw::c_double; 29] =
    [-(20 as std::os::raw::c_int) as std::os::raw::c_double,
     -(1 as std::os::raw::c_int) as std::os::raw::c_double,
     0 as std::os::raw::c_int as std::os::raw::c_double, 0.1f64, 0.5f64, 0.7f64,
     1 as std::os::raw::c_int as std::os::raw::c_double, 2 as std::os::raw::c_int as std::os::raw::c_double,
     2.5f64, 3 as std::os::raw::c_int as std::os::raw::c_double,
     4 as std::os::raw::c_int as std::os::raw::c_double, 5 as std::os::raw::c_int as std::os::raw::c_double,
     6 as std::os::raw::c_int as std::os::raw::c_double, 7 as std::os::raw::c_int as std::os::raw::c_double,
     8 as std::os::raw::c_int as std::os::raw::c_double, 9 as std::os::raw::c_int as std::os::raw::c_double,
     10 as std::os::raw::c_int as std::os::raw::c_double, 11 as std::os::raw::c_int as std::os::raw::c_double,
     17 as std::os::raw::c_int as std::os::raw::c_double, 18 as std::os::raw::c_int as std::os::raw::c_double,
     19 as std::os::raw::c_int as std::os::raw::c_double, 20 as std::os::raw::c_int as std::os::raw::c_double,
     21 as std::os::raw::c_int as std::os::raw::c_double, 22 as std::os::raw::c_int as std::os::raw::c_double,
     23 as std::os::raw::c_int as std::os::raw::c_double, 24 as std::os::raw::c_int as std::os::raw::c_double,
     25 as std::os::raw::c_int as std::os::raw::c_double, 26 as std::os::raw::c_int as std::os::raw::c_double,
     100 as std::os::raw::c_int as std::os::raw::c_double];
#[no_mangle]
pub static mut dummy_in: [std::os::raw::c_double; 20] =
    [1 as std::os::raw::c_int as std::os::raw::c_double, 2 as std::os::raw::c_int as std::os::raw::c_double,
     3 as std::os::raw::c_int as std::os::raw::c_double, 4 as std::os::raw::c_int as std::os::raw::c_double,
     5 as std::os::raw::c_int as std::os::raw::c_double, 6 as std::os::raw::c_int as std::os::raw::c_double,
     7 as std::os::raw::c_int as std::os::raw::c_double, 8 as std::os::raw::c_int as std::os::raw::c_double,
     9 as std::os::raw::c_int as std::os::raw::c_double, 10 as std::os::raw::c_int as std::os::raw::c_double,
     11 as std::os::raw::c_int as std::os::raw::c_double, 12 as std::os::raw::c_int as std::os::raw::c_double,
     13 as std::os::raw::c_int as std::os::raw::c_double, 14 as std::os::raw::c_int as std::os::raw::c_double,
     15 as std::os::raw::c_int as std::os::raw::c_double, 16 as std::os::raw::c_int as std::os::raw::c_double,
     17 as std::os::raw::c_int as std::os::raw::c_double, 18 as std::os::raw::c_int as std::os::raw::c_double,
     19 as std::os::raw::c_int as std::os::raw::c_double,
     20 as std::os::raw::c_int as std::os::raw::c_double];
#[no_mangle]
pub static mut dummy_in0: [std::os::raw::c_double; 20] =
    [0 as std::os::raw::c_int as std::os::raw::c_double, 0 as std::os::raw::c_int as std::os::raw::c_double,
     0 as std::os::raw::c_int as std::os::raw::c_double, 0 as std::os::raw::c_int as std::os::raw::c_double,
     0 as std::os::raw::c_int as std::os::raw::c_double, 0 as std::os::raw::c_int as std::os::raw::c_double,
     0 as std::os::raw::c_int as std::os::raw::c_double, 0 as std::os::raw::c_int as std::os::raw::c_double,
     0 as std::os::raw::c_int as std::os::raw::c_double, 0 as std::os::raw::c_int as std::os::raw::c_double,
     0 as std::os::raw::c_int as std::os::raw::c_double, 0 as std::os::raw::c_int as std::os::raw::c_double,
     0 as std::os::raw::c_int as std::os::raw::c_double, 0 as std::os::raw::c_int as std::os::raw::c_double,
     0 as std::os::raw::c_int as std::os::raw::c_double, 0 as std::os::raw::c_int as std::os::raw::c_double,
     0 as std::os::raw::c_int as std::os::raw::c_double, 0 as std::os::raw::c_int as std::os::raw::c_double,
     0 as std::os::raw::c_int as std::os::raw::c_double, 0 as std::os::raw::c_int as std::os::raw::c_double];
#[no_mangle]
pub static mut dummy_ot: [std::os::raw::c_double; 20] =
    [1 as std::os::raw::c_int as std::os::raw::c_double, 2 as std::os::raw::c_int as std::os::raw::c_double,
     3 as std::os::raw::c_int as std::os::raw::c_double, 4 as std::os::raw::c_int as std::os::raw::c_double,
     5 as std::os::raw::c_int as std::os::raw::c_double, 6 as std::os::raw::c_int as std::os::raw::c_double,
     7 as std::os::raw::c_int as std::os::raw::c_double, 8 as std::os::raw::c_int as std::os::raw::c_double,
     9 as std::os::raw::c_int as std::os::raw::c_double, 10 as std::os::raw::c_int as std::os::raw::c_double,
     11 as std::os::raw::c_int as std::os::raw::c_double, 12 as std::os::raw::c_int as std::os::raw::c_double,
     13 as std::os::raw::c_int as std::os::raw::c_double, 14 as std::os::raw::c_int as std::os::raw::c_double,
     15 as std::os::raw::c_int as std::os::raw::c_double, 16 as std::os::raw::c_int as std::os::raw::c_double,
     17 as std::os::raw::c_int as std::os::raw::c_double, 18 as std::os::raw::c_int as std::os::raw::c_double,
     19 as std::os::raw::c_int as std::os::raw::c_double,
     20 as std::os::raw::c_int as std::os::raw::c_double];
#[no_mangle]
pub fn banner() {
    println!("  ______ _    _ __________________ _____  ");
    println!(" |  ____| |  | |___  /___  /  ____|  __ \\ ");
    println!(" | |__  | |  | |  / /   / /| |__  | |__) |");
    println!(" |  __| | |  | | / /   / / |  __| |  _  / ");
    println!(" | |    | |__| |/ /__ / /__| |____| | \\ \\ ");
    println!(" |_|     \\____//_____/_____|______|_|  \\_\\\n");
    println!("This program tries each indicator with a lot of options.");
    println!("It\'s good for checking for crashes or assertion failures.");
    println!("Use with a memory tool to check for memory errors in ti.\n");
}
#[no_mangle]
fn check_output(
    info: &ti_indicator_info,
    size: i32,
    inputs: &[*const f64],
    options: &[f64],
    outputs: &[*mut f64],
) {
    let s = unsafe { (info.start.expect("non-null function pointer"))(options.as_ptr()) };
    let mut o = 0;
    while o < info.outputs {
        let mut max = 0.0;
        let mut min = 0.0;
        let mut i = 0;
        while i < size - s {
            let op = unsafe { *(*outputs.get_unchecked(o as usize)).offset(i as isize) };
            let in_0 = unsafe { *(*inputs.get_unchecked(0)).offset((i + s) as isize) };
            max = if in_0 > max { in_0 } else { max };
            min = if in_0 < min { in_0 } else { min };
            match info.type_0 {
                1 => {
                    if op > max * 1.5 + 2.0
                        || op < min * 0.5 - 2.0
                    {
                        let mut k = 0;
                        let mut j = 0;
                        unsafe {
                            printf(b"\nInputs:\x00" as *const u8 as *const i8);
                            k = 0;
                            while k < size {
                                printf(
                                    b" %f\x00" as *const u8 as *const i8,
                                    *(*inputs.get_unchecked(0)).offset(k as isize),
                                );
                                k += 1;
                            }
                            printf(b"\nOptions:\x00" as *const u8 as *const i8);
                            k = 0;
                            while k < info.options {
                                printf(b" %f\x00" as *const u8 as *const i8, *options.get_unchecked(k as usize));
                                k += 1;
                            }
                            j = 0;
                            while j < info.outputs {
                                printf(b"\nOutput[%d]:\x00" as *const u8 as *const i8, j);
                                k = 0;
                                while k < size {
                                    printf(
                                        b" %f\x00" as *const u8 as *const i8,
                                        *(*outputs.get_unchecked(j as usize)).offset(k as isize),
                                    );
                                    k += 1;
                                }
                                j += 1;
                            }
                            printf(b"\nERROR Output is out of range for input: input: %f output: %f\n\x00"
                                       as *const u8 as *const i8, in_0, op);
                            if 0 == 0 {
                                __assert_rtn(
                                    (b"check_output\x00").as_ptr() as *const i8,
                                    (b"fuzzer.c\x00").as_ptr() as *const i8,
                                    94,
                                    (b"0\x00").as_ptr() as *const i8,
                                );
                            }
                        }
                    }
                }
                _ => {}
            }
            i += 1;
        }
        o += 1;
    }
}
#[no_mangle]
fn stress(info: &ti_indicator_info) {
    let opt_count = info.options;
    unsafe {
        printf(
            b"%s (%s) (%d options)\n\x00" as *const u8 as *const i8,
            info.name,
            info.full_name,
            opt_count,
        );
    }
    let mut inputs: [*const f64; 10] = [0 as *const f64; 10];
    let mut inputs0: [*const f64; 10] = [0 as *const f64; 10];
    let mut outputs: [*mut f64; 10] = [0 as *mut f64; 10];
    let mut i = 0;
    while i < 10 {
        inputs[i as usize] = if i < info.inputs {
            unsafe { dummy_in.as_mut_ptr() }
        } else {
            0 as *mut f64
        };
        inputs0[i as usize] = if i < info.inputs {
            unsafe { dummy_in0.as_mut_ptr() }
        } else {
            0 as *mut f64
        };
        outputs[i as usize] = if i < info.outputs {
            unsafe { dummy_ot.as_mut_ptr() }
        } else {
            0 as *mut f64
        };
        i += 1;
    }
    let mut options_index: [i32; 11] = [0; 11];
    let mut options: [f64; 10] = [0.0; 10];
    let choices = (std::mem::size_of::<[f64; 29]>() / std::mem::size_of::<f64>()) as i32;
    let size = (std::mem::size_of::<[f64; 20]>() / std::mem::size_of::<f64>()) as i32;
    let mut j = 0;
    let mut count = 0;
    loop {
        count += 1;
        j = 0;
        while j < opt_count {
            options[j as usize] = unsafe { optionsd[options_index[j as usize] as usize] };
            unsafe {
                printf(
                    b" %f\x00" as *const u8 as *const i8,
                    options[j as usize],
                );
            }
            j += 1;
        }
        let mut r;
        unsafe {
            printf(b" 0\x00" as *const u8 as *const i8);
            r = (info.indicator.expect("non-null function pointer"))(
                0,
                inputs.as_mut_ptr(),
                options.as_mut_ptr(),
                outputs.as_mut_ptr(),
            );
            if r == 0 {
                check_output(
                    info,
                    0,
                    inputs.as_slice(),
                    &options,
                    outputs.as_slice(),
                );
            }
            printf(b" 1\x00" as *const u8 as *const i8);
            r = (info.indicator.expect("non-null function pointer"))(
                1,
                inputs.as_mut_ptr(),
                options.as_mut_ptr(),
                outputs.as_mut_ptr(),
            );
            if r == 0 {
                check_output(
                    info,
                    1,
                    inputs.as_slice(),
                    &options,
                    outputs.as_slice(),
                );
            }
            printf(b" 2\x00" as *const u8 as *const i8);
            r = (info.indicator.expect("non-null function pointer"))(
                2,
                inputs.as_mut_ptr(),
                options.as_mut_ptr(),
                outputs.as_mut_ptr(),
            );
            if r == 0 {
                check_output(
                    info,
                    2,
                    inputs.as_slice(),
                    &options,
                    outputs.as_slice(),
                );
            }
            printf(b" 3\x00" as *const u8 as *const i8);
            r = (info.indicator.expect("non-null function pointer"))(
                3,
                inputs.as_mut_ptr(),
                options.as_mut_ptr(),
                outputs.as_mut_ptr(),
            );
            if r == 0 {
                check_output(
                    info,
                    3,
                    inputs.as_slice(),
                    &options,
                    outputs.as_slice(),
                );
            }
            printf(b" %d\x00" as *const u8 as *const i8, size);
            r = (info.indicator.expect("non-null function pointer"))(
                size,
                inputs.as_mut_ptr(),
                options.as_mut_ptr(),
                outputs.as_mut_ptr(),
            );
            if r == 0 {
                check_output(
                    info,
                    size,
                    inputs.as_slice(),
                    &options,
                    outputs.as_slice(),
                );
            }
            printf(b" 0s\x00" as *const u8 as *const i8);
            r = (info.indicator.expect("non-null function pointer"))(
                size,
                inputs0.as_mut_ptr(),
                options.as_mut_ptr(),
                outputs.as_mut_ptr(),
            );
            if r == 0 {
                check_output(
                    info,
                    size,
                    inputs0.as_slice(),
                    &options,
                    outputs.as_slice(),
                );
            }
            printf(
                b"\r                                                  \r\x00"
                    as *const u8 as *const i8,
            );
        }
        j = 0;
        loop {
            options_index[j as usize] = (options_index[j as usize] + 1) % choices;
            let fresh0 = j;
            j = j + 1;
            if options_index[fresh0 as usize] == 0 {
                break;
            }
        }
        if !(j <= opt_count) {
            break;
        }
    }
    unsafe {
        if !(0.1 > (count as f64 - pow(choices as f64, opt_count as f64)).abs()) {
            __assert_rtn(
                (b"stress\x00").as_ptr() as *const i8,
                (b"fuzzer.c\x00").as_ptr() as *const i8,
                154,
                (b".1 > fabs(count - (pow(choices, opt_count)))\x00").as_ptr() as *const i8,
            );
        }
    }
}
fn main_0(argc: i32, argv: *mut *mut i8) -> i32 {
    unsafe { banner() };
    if argc > 1 {
        let indicator_name = unsafe { *argv.offset(1) };
        let info = unsafe { ti_find_indicator(indicator_name) };
        if let Some(info) = unsafe { info.as_ref() } {
            stress(info);
        }
    } else {
        let mut info_0 = unsafe { ti_indicators.as_ptr() };
        loop {
            let info = unsafe { &*info_0 };
            if info.name.is_null() {
                break;
            }
            stress(info);
            info_0 = unsafe { info_0.offset(1) };
        }
    }
    unsafe {
        printf(
            b"\r                                                  \rDone\n\x00"
                as *const u8 as *const i8,
        );
    }
    0
}
pub fn main() {
    let args: Vec<*mut std::os::raw::c_char> = std::env::args()
        .map(|arg| std::ffi::CString::new(arg).expect("Failed to convert argument into CString.").into_raw())
        .collect();
    let argc = args.len() as i32;
    let argv = args.as_ptr() as *mut *mut std::os::raw::c_char;
    let exit_code = unsafe { main_0(argc, argv) };
    std::process::exit(exit_code as i32);
}
