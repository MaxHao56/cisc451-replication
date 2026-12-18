
extern "C" {
    
    #[no_mangle]
    fn fclose(_: *mut FILE) -> std::os::raw::c_int;
    #[no_mangle]
    fn fopen(_: *const std::os::raw::c_char, _: *const std::os::raw::c_char) -> *mut FILE;
    
    
    
    
    #[no_mangle]
    fn printf(_: *const std::os::raw::c_char, _: ...) -> std::os::raw::c_int;
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    #[no_mangle]
    fn fabs(_: std::os::raw::c_double) -> std::os::raw::c_double;
    #[no_mangle]
    fn clock() -> clock_t;
    #[no_mangle]
    fn srand(_: std::os::raw::c_uint);
}
pub use crate::genann::genann_act_sigmoid;
pub use crate::genann::genann_act_sigmoid_cached;
pub use crate::genann::genann_act_threshold;
pub use crate::genann::genann_copy;
pub use crate::genann::genann_free;
pub use crate::genann::genann_init;
pub use crate::genann::genann_randomize;
pub use crate::genann::genann_read;
pub use crate::genann::genann_run;
pub use crate::genann::genann_train;
pub use crate::genann::genann_write;
pub use crate::genann::__sFILEX;
pub type __int64_t = crate::example3::__int64_t;
pub type __darwin_clock_t = std::os::raw::c_ulong;
pub type __darwin_off_t = crate::example3::__darwin_off_t;
pub type fpos_t = crate::example3::fpos_t;
// #[derive(Copy, Clone)]

pub type __sbuf = crate::example3::__sbuf;
// #[derive(Copy, Clone)]

pub type __sFILE = crate::example3::__sFILE;
pub type FILE = crate::example3::FILE;
pub type genann_actfun = crate::example1::genann_actfun;
// #[derive(Copy, Clone)]

pub type genann = crate::example1::genann;
pub type clock_t = __darwin_clock_t;
static mut lfails: std::os::raw::c_int = 0 as std::os::raw::c_int;
static mut ltests: std::os::raw::c_int = 0 as std::os::raw::c_int;
/*
 * GENANN - Minimal C Artificial Neural Network
 *
 * Copyright (c) 2015, 2016 Lewis Van Winkle
 *
 * http://CodePlea.com
 *
 * This software is provided 'as-is', without any express or implied
 * warranty. In no event will the authors be held liable for any damages
 * arising from the use of this software.
 *
 * Permission is granted to anyone to use this software for any purpose,
 * including commercial applications, and to alter it and redistribute it
 * freely, subject to the following restrictions:
 *
 * 1. The origin of this software must not be misrepresented; you must not
 *    claim that you wrote the original software. If you use this software
 *    in a product, an acknowledgement in the product documentation would be
 *    appreciated but is not required.
 * 2. Altered source versions must be plainly marked as such, and must not be
 *    misrepresented as being the original software.
 * 3. This notice may not be removed or altered from any source distribution.
 *
 */
#[no_mangle]
pub fn basic() {
    let mut ann = genann_init(1, 0, 0, 1);
    unsafe { ltests += 1 };
    if unsafe { (*ann).total_weights } != 2 {
        unsafe { lfails += 1 };
        unsafe {
            printf(
                b"%s:%d (%d != %d)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                37,
                (*ann).total_weights,
                2,
            );
        }
    }
    let mut a: f64 = 0.0;
    a = 0 as i32 as f64;
    unsafe { (*(*ann).weight.offset(0 as isize)) = 0.0 };
    unsafe { (*(*ann).weight.offset(1 as isize)) = 0.0 };
    unsafe { ltests += 1 };
    if (0.5f64 - unsafe { *genann_run(ann, &mut a) }).abs() > 0.001f64 {
        unsafe { lfails += 1 };
        unsafe {
            printf(
                b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                44,
                0.5f64,
                *genann_run(ann, &mut a),
            );
        }
    }
    a = 1 as i32 as f64;
    unsafe { ltests += 1 };
    if (0.5f64 - unsafe { *genann_run(ann, &mut a) }).abs() > 0.001f64 {
        unsafe { lfails += 1 };
        unsafe {
            printf(
                b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                47,
                0.5f64,
                *genann_run(ann, &mut a),
            );
        }
    }
    a = 11 as i32 as f64;
    unsafe { ltests += 1 };
    if (0.5f64 - unsafe { *genann_run(ann, &mut a) }).abs() > 0.001f64 {
        unsafe { lfails += 1 };
        unsafe {
            printf(
                b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                50,
                0.5f64,
                *genann_run(ann, &mut a),
            );
        }
    }
    a = 1 as i32 as f64;
    unsafe { (*(*ann).weight.offset(0 as isize)) = 1.0 };
    unsafe { (*(*ann).weight.offset(1 as isize)) = 1.0 };
    unsafe { ltests += 1 };
    if (0.5f64 - unsafe { *genann_run(ann, &mut a) }).abs() > 0.001f64 {
        unsafe { lfails += 1 };
        unsafe {
            printf(
                b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                55,
                0.5f64,
                *genann_run(ann, &mut a),
            );
        }
    }
    a = 10 as i32 as f64;
    unsafe { (*(*ann).weight.offset(0 as isize)) = 1.0 };
    unsafe { (*(*ann).weight.offset(1 as isize)) = 1.0 };
    unsafe { ltests += 1 };
    if (1.0f64 - unsafe { *genann_run(ann, &mut a) }).abs() > 0.001f64 {
        unsafe { lfails += 1 };
        unsafe {
            printf(
                b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                60,
                1.0f64,
                *genann_run(ann, &mut a),
            );
        }
    }
    a = -(10 as i32) as f64;
    unsafe { ltests += 1 };
    if (0.0f64 - unsafe { *genann_run(ann, &mut a) }).abs() > 0.001f64 {
        unsafe { lfails += 1 };
        unsafe {
            printf(
                b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                63,
                0.0f64,
                *genann_run(ann, &mut a),
            );
        }
    }
    genann_free(ann);
}
#[no_mangle]
pub fn xor() {
    let mut ann = genann_init(2, 1, 2, 1);
    unsafe { (*ann).activation_hidden = Some(genann_act_threshold) };
    unsafe { (*ann).activation_output = Some(genann_act_threshold) };
    unsafe { ltests += 1 };
    if unsafe { (*ann).total_weights } != 9 {
        unsafe { lfails += 1 };
        unsafe {
            printf(
                b"%s:%d (%d != %d)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                74,
                (*ann).total_weights,
                9,
            );
        }
    }
    /* First hidden. */
    unsafe { (*(*ann).weight.offset(0 as isize)) = 0.5f64 };
    unsafe { (*(*ann).weight.offset(1 as isize)) = 1 as i32 as f64 };
    unsafe { (*(*ann).weight.offset(2 as isize)) = 1 as i32 as f64 };
    /* Second hidden. */
    unsafe { (*(*ann).weight.offset(3 as isize)) = 1 as i32 as f64 };
    unsafe { (*(*ann).weight.offset(4 as isize)) = 1 as i32 as f64 };
    unsafe { (*(*ann).weight.offset(5 as isize)) = 1 as i32 as f64 };
    /* Output. */
    unsafe { (*(*ann).weight.offset(6 as isize)) = 0.5f64 };
    unsafe { (*(*ann).weight.offset(7 as isize)) = 1 as i32 as f64 };
    unsafe { (*(*ann).weight.offset(8 as isize)) = -(1 as i32) as f64 };
    let mut input: [[f64; 2]; 4] = [
        [0 as i32 as f64, 0 as i32 as f64],
        [0 as i32 as f64, 1 as i32 as f64],
        [1 as i32 as f64, 0 as i32 as f64],
        [1 as i32 as f64, 1 as i32 as f64],
    ];
    let output: [f64; 4] = [
        0 as i32 as f64,
        1 as i32 as f64,
        1 as i32 as f64,
        0 as i32 as f64,
    ];
    unsafe { ltests += 1 };
    if (output[0] - unsafe { *genann_run(ann, &mut input[0][0]) }).abs() > 0.001f64 {
        unsafe { lfails += 1 };
        unsafe {
            printf(
                b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                95,
                output[0],
                *genann_run(ann, &mut input[0][0]),
            );
        }
    }
    unsafe { ltests += 1 };
    if (output[1] - unsafe { *genann_run(ann, &mut input[1][0]) }).abs() > 0.001f64 {
        unsafe { lfails += 1 };
        unsafe {
            printf(
                b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                96,
                output[1],
                *genann_run(ann, &mut input[1][0]),
            );
        }
    }
    unsafe { ltests += 1 };
    if (output[2] - unsafe { *genann_run(ann, &mut input[2][0]) }).abs() > 0.001f64 {
        unsafe { lfails += 1 };
        unsafe {
            printf(
                b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                97,
                output[2],
                *genann_run(ann, &mut input[2][0]),
            );
        }
    }
    unsafe { ltests += 1 };
    if (output[3] - unsafe { *genann_run(ann, &mut input[3][0]) }).abs() > 0.001f64 {
        unsafe { lfails += 1 };
        unsafe {
            printf(
                b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                98,
                output[3],
                *genann_run(ann, &mut input[3][0]),
            );
        }
    }
    genann_free(ann);
}
#[no_mangle]
pub unsafe extern "C" fn backprop() {
    let mut ann: *mut genann =
        genann_init(1 as std::os::raw::c_int, 0 as std::os::raw::c_int, 0 as std::os::raw::c_int,
                    1 as std::os::raw::c_int);
    let mut input: std::os::raw::c_double = 0.;
    let mut output: std::os::raw::c_double = 0.;
    input = 0.5f64;
    output = 1 as std::os::raw::c_int as std::os::raw::c_double;
    let mut first_try: std::os::raw::c_double = *genann_run(ann, &mut input);
    genann_train(ann, &mut input, &mut output, 0.5f64);
    let mut second_try: std::os::raw::c_double = *genann_run(ann, &mut input);
    ltests += 1;
    if !(fabs(first_try - output) > fabs(second_try - output)) {
        lfails += 1;
        printf(b"%s:%d error \n\x00" as *const u8 as *const std::os::raw::c_char,
               b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
               114 as std::os::raw::c_int);
    }
    genann_free(ann);
}
#[no_mangle]
pub fn train_and() {
    let mut input: [[f64; 2]; 4] = [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]];
    let mut output: [f64; 4] = [0.0, 0.0, 0.0, 1.0];
    let mut ann: *mut genann =
        unsafe { genann_init(2, 0, 0, 1) };
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    i = 0;
    while i < 50 {
        j = 0;
        while j < 4 {
            unsafe {
                genann_train(ann, input[j as usize].as_mut_ptr(),
                             output.as_mut_ptr().offset(j as isize), 0.8f64);
            }
            j += 1
        }
        i += 1
    }
    unsafe {
        (*ann).activation_output =
            Some(genann_act_threshold as
                 unsafe extern "C" fn(_: std::os::raw::c_double) -> std::os::raw::c_double);
    }
    unsafe { ltests += 1; }
    unsafe {
        if fabs(output[0] -
                    *genann_run(ann,
                                input[0].as_mut_ptr())) >
               0.001f64 {
            unsafe { lfails += 1; }
            printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                   b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                   135, output[0],
                   *genann_run(ann,
                               input[0].as_mut_ptr()));
        }
    }
    unsafe { ltests += 1; }
    unsafe {
        if fabs(output[1] -
                    *genann_run(ann,
                                input[1].as_mut_ptr())) >
               0.001f64 {
            unsafe { lfails += 1; }
            printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                   b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                   136, output[1],
                   *genann_run(ann,
                               input[1].as_mut_ptr()));
        }
    }
    unsafe { ltests += 1; }
    unsafe {
        if fabs(output[2] -
                    *genann_run(ann,
                                input[2].as_mut_ptr())) >
               0.001f64 {
            unsafe { lfails += 1; }
            printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                   b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                   137, output[2],
                   *genann_run(ann,
                               input[2].as_mut_ptr()));
        }
    }
    unsafe { ltests += 1; }
    unsafe {
        if fabs(output[3] -
                    *genann_run(ann,
                                input[3].as_mut_ptr())) >
               0.001f64 {
            unsafe { lfails += 1; }
            printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                   b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                   138, output[3],
                   *genann_run(ann,
                               input[3].as_mut_ptr()));
        }
    }
    genann_free(ann);
}
#[no_mangle]
pub fn train_or() {
    let mut input: [[f64; 2]; 4] = [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]];
    let mut output: [f64; 4] = [0.0, 1.0, 1.0, 1.0];
    let mut ann: *mut genann =
        unsafe { genann_init(2, 0, 0, 1) };
    unsafe { genann_randomize(ann); }
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    i = 0;
    while i < 50 {
        j = 0;
        while j < 4 {
            unsafe {
                genann_train(ann, input[j as usize].as_mut_ptr(),
                             output.as_mut_ptr().offset(j as isize), 0.8f64);
            }
            j += 1
        }
        i += 1
    }
    unsafe {
        (*ann).activation_output =
            Some(genann_act_threshold as
                 unsafe extern "C" fn(_: std::os::raw::c_double) -> std::os::raw::c_double);
    }
    unsafe { ltests += 1; }
    unsafe {
        if fabs(output[0] -
                    *genann_run(ann,
                                input[0].as_mut_ptr())) >
               0.001f64 {
            unsafe { lfails += 1; }
            printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                   b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                   160, output[0],
                   *genann_run(ann,
                               input[0].as_mut_ptr()));
        }
    }
    unsafe { ltests += 1; }
    unsafe {
        if fabs(output[1] -
                    *genann_run(ann,
                                input[1].as_mut_ptr())) >
               0.001f64 {
            unsafe { lfails += 1; }
            printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                   b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                   161, output[1],
                   *genann_run(ann,
                               input[1].as_mut_ptr()));
        }
    }
    unsafe { ltests += 1; }
    unsafe {
        if fabs(output[2] -
                    *genann_run(ann,
                                input[2].as_mut_ptr())) >
               0.001f64 {
            unsafe { lfails += 1; }
            printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                   b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                   162, output[2],
                   *genann_run(ann,
                               input[2].as_mut_ptr()));
        }
    }
    unsafe { ltests += 1; }
    unsafe {
        if fabs(output[3] -
                    *genann_run(ann,
                                input[3].as_mut_ptr())) >
               0.001f64 {
            unsafe { lfails += 1; }
            printf(b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                   b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                   163, output[3],
                   *genann_run(ann,
                               input[3].as_mut_ptr()));
        }
    }
    genann_free(ann);
}
#[no_mangle]
pub fn train_xor() {
    let mut input: [[f64; 2]; 4] = [
        [0.0, 0.0],
        [0.0, 1.0],
        [1.0, 0.0],
        [1.0, 1.0],
    ];
    let mut output: [f64; 4] = [0.0, 1.0, 1.0, 0.0];

    let ann: *mut genann = genann_init(2, 1, 2, 1);

    for i in 0..500 {
        for j in 0..4 {
            unsafe {
                genann_train(
                    ann,
                    input[j as usize].as_mut_ptr(),
                    output.as_mut_ptr().offset(j as isize),
                    3.0,
                );
            }
        }
    }

    unsafe {
        (*ann).activation_output = Some(genann_act_threshold);

        ltests += 1;
        if (output[0] - *genann_run(ann, input[0].as_mut_ptr())).abs() > 0.001 {
            lfails += 1;
            printf(
                b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                186,
                output[0],
                *genann_run(ann, input[0].as_mut_ptr()),
            );
        }

        ltests += 1;
        if (output[1] - *genann_run(ann, input[1].as_mut_ptr())).abs() > 0.001 {
            lfails += 1;
            printf(
                b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                187,
                output[1],
                *genann_run(ann, input[1].as_mut_ptr()),
            );
        }

        ltests += 1;
        if (output[2] - *genann_run(ann, input[2].as_mut_ptr())).abs() > 0.001 {
            lfails += 1;
            printf(
                b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                188,
                output[2],
                *genann_run(ann, input[2].as_mut_ptr()),
            );
        }

        ltests += 1;
        if (output[3] - *genann_run(ann, input[3].as_mut_ptr())).abs() > 0.001 {
            lfails += 1;
            printf(
                b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                189,
                output[3],
                *genann_run(ann, input[3].as_mut_ptr()),
            );
        }

        genann_free(ann);
    }
}
#[no_mangle]
pub fn persist() {
    let first: *mut genann = genann_init(1000, 5, 50, 10);
    let mut out: *mut FILE = unsafe {
        fopen(
            b"persist.txt\x00" as *const u8 as *const std::os::raw::c_char,
            b"w\x00" as *const u8 as *const std::os::raw::c_char,
        )
    };
    unsafe {
        genann_write(first, out);
        fclose(out);
    }

    let mut in_0: *mut FILE = unsafe {
        fopen(
            b"persist.txt\x00" as *const u8 as *const std::os::raw::c_char,
            b"r\x00" as *const u8 as *const std::os::raw::c_char,
        )
    };
    let second: *mut genann = unsafe { genann_read(in_0) };
    unsafe {
        fclose(out);

        ltests += 1;
        if (*first).inputs != (*second).inputs {
            lfails += 1;
            printf(
                b"%s:%d (%d != %d)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                208,
                (*first).inputs,
                (*second).inputs,
            );
        }

        ltests += 1;
        if (*first).hidden_layers != (*second).hidden_layers {
            lfails += 1;
            printf(
                b"%s:%d (%d != %d)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                209,
                (*first).hidden_layers,
                (*second).hidden_layers,
            );
        }

        ltests += 1;
        if (*first).hidden != (*second).hidden {
            lfails += 1;
            printf(
                b"%s:%d (%d != %d)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                210,
                (*first).hidden,
                (*second).hidden,
            );
        }

        ltests += 1;
        if (*first).outputs != (*second).outputs {
            lfails += 1;
            printf(
                b"%s:%d (%d != %d)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                211,
                (*first).outputs,
                (*second).outputs,
            );
        }

        ltests += 1;
        if (*first).total_weights != (*second).total_weights {
            lfails += 1;
            printf(
                b"%s:%d (%d != %d)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                212,
                (*first).total_weights,
                (*second).total_weights,
            );
        }

        for i in 0..(*first).total_weights {
            ltests += 1;
            if (*(*first).weight.offset(i as isize) != *(*second).weight.offset(i as isize)) {
                lfails += 1;
                printf(
                    b"%s:%d error \n\x00" as *const u8 as *const std::os::raw::c_char,
                    b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                    216,
                );
            }
        }

        genann_free(first);
        genann_free(second);
    }
}
#[no_mangle]
fn copy() {
    let first = unsafe { genann_init(1000, 5, 50, 10) };
    let second = unsafe { genann_copy(first) };

    unsafe { ltests += 1 };
    if unsafe { (*first).inputs != (*second).inputs } {
        unsafe { lfails += 1 };
        unsafe {
            printf(
                b"%s:%d (%d != %d)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                229,
                (*first).inputs,
                (*second).inputs,
            );
        }
    }

    unsafe { ltests += 1 };
    if unsafe { (*first).hidden_layers != (*second).hidden_layers } {
        unsafe { lfails += 1 };
        unsafe {
            printf(
                b"%s:%d (%d != %d)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                230,
                (*first).hidden_layers,
                (*second).hidden_layers,
            );
        }
    }

    unsafe { ltests += 1 };
    if unsafe { (*first).hidden != (*second).hidden } {
        unsafe { lfails += 1 };
        unsafe {
            printf(
                b"%s:%d (%d != %d)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                231,
                (*first).hidden,
                (*second).hidden,
            );
        }
    }

    unsafe { ltests += 1 };
    if unsafe { (*first).outputs != (*second).outputs } {
        unsafe { lfails += 1 };
        unsafe {
            printf(
                b"%s:%d (%d != %d)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                232,
                (*first).outputs,
                (*second).outputs,
            );
        }
    }

    unsafe { ltests += 1 };
    if unsafe { (*first).total_weights != (*second).total_weights } {
        unsafe { lfails += 1 };
        unsafe {
            printf(
                b"%s:%d (%d != %d)\n\x00" as *const u8 as *const std::os::raw::c_char,
                b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                233,
                (*first).total_weights,
                (*second).total_weights,
            );
        }
    }

    let mut i = 0;
    while i < unsafe { (*first).total_weights } {
        unsafe { ltests += 1 };
        if unsafe { ((*first).weight.offset(i as isize).read() - (*second).weight.offset(i as isize).read()).abs() > 0.001 } {
            unsafe { lfails += 1 };
            unsafe {
                printf(
                    b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                    b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                    237,
                    (*first).weight.offset(i as isize).read(),
                    (*second).weight.offset(i as isize).read(),
                );
            }
        }
        i += 1;
    }

    unsafe { genann_free(first) };
    unsafe { genann_free(second) };
}
#[no_mangle]
fn sigmoid() {
    let mut i = -20.0;
    let max = 20.0;
    let d = 0.0001;
    while i < max {
        unsafe { ltests += 1 };
        if unsafe { (genann_act_sigmoid(i) - genann_act_sigmoid_cached(i)).abs() > 0.001 } {
            unsafe { lfails += 1 };
            unsafe {
                printf(
                    b"%s:%d (%f != %f)\n\x00" as *const u8 as *const std::os::raw::c_char,
                    b"test.c\x00" as *const u8 as *const std::os::raw::c_char,
                    251,
                    genann_act_sigmoid(i),
                    genann_act_sigmoid_cached(i),
                );
            }
        }
        i += d;
    }
}
fn main_0(argc: i32, argv: *mut *mut i8) -> i32 {
    unsafe {
        printf(
            b"GENANN TEST SUITE\n\x00" as *const u8 as *const std::os::raw::c_char,
        );
    }
    unsafe { srand(100 as u32) };
    let ts = unsafe { ltests };
    let fs = unsafe { lfails };
    let start = unsafe { clock() };
    unsafe {
        printf(
            b"\t%-14s\x00" as *const u8 as *const std::os::raw::c_char,
            b"basic\x00" as *const u8 as *const std::os::raw::c_char,
        );
    }
    unsafe { basic() };
    unsafe {
        printf(
            b"pass:%2d   fail:%2d   %4dms\n\x00" as *const u8 as
                *const std::os::raw::c_char,
            ltests - ts - (lfails - fs),
            lfails - fs,
            clock().wrapping_sub(start).wrapping_mul(1000).wrapping_div(1000000) as i32,
        );
    }
    let ts_0 = unsafe { ltests };
    let fs_0 = unsafe { lfails };
    let start_0 = unsafe { clock() };
    unsafe {
        printf(
            b"\t%-14s\x00" as *const u8 as *const std::os::raw::c_char,
            b"xor\x00" as *const u8 as *const std::os::raw::c_char,
        );
    }
    unsafe { xor() };
    unsafe {
        printf(
            b"pass:%2d   fail:%2d   %4dms\n\x00" as *const u8 as
                *const std::os::raw::c_char,
            ltests - ts_0 - (lfails - fs_0),
            lfails - fs_0,
            clock().wrapping_sub(start_0).wrapping_mul(1000).wrapping_div(1000000) as i32,
        );
    }
    let ts_1 = unsafe { ltests };
    let fs_1 = unsafe { lfails };
    let start_1 = unsafe { clock() };
    unsafe {
        printf(
            b"\t%-14s\x00" as *const u8 as *const std::os::raw::c_char,
            b"backprop\x00" as *const u8 as *const std::os::raw::c_char,
        );
    }
    unsafe { backprop() };
    unsafe {
        printf(
            b"pass:%2d   fail:%2d   %4dms\n\x00" as *const u8 as
                *const std::os::raw::c_char,
            ltests - ts_1 - (lfails - fs_1),
            lfails - fs_1,
            clock().wrapping_sub(start_1).wrapping_mul(1000).wrapping_div(1000000) as i32,
        );
    }
    let ts_2 = unsafe { ltests };
    let fs_2 = unsafe { lfails };
    let start_2 = unsafe { clock() };
    unsafe {
        printf(
            b"\t%-14s\x00" as *const u8 as *const std::os::raw::c_char,
            b"train and\x00" as *const u8 as *const std::os::raw::c_char,
        );
    }
    unsafe { train_and() };
    unsafe {
        printf(
            b"pass:%2d   fail:%2d   %4dms\n\x00" as *const u8 as
                *const std::os::raw::c_char,
            ltests - ts_2 - (lfails - fs_2),
            lfails - fs_2,
            clock().wrapping_sub(start_2).wrapping_mul(1000).wrapping_div(1000000) as i32,
        );
    }
    let ts_3 = unsafe { ltests };
    let fs_3 = unsafe { lfails };
    let start_3 = unsafe { clock() };
    unsafe {
        printf(
            b"\t%-14s\x00" as *const u8 as *const std::os::raw::c_char,
            b"train or\x00" as *const u8 as *const std::os::raw::c_char,
        );
    }
    unsafe { train_or() };
    unsafe {
        printf(
            b"pass:%2d   fail:%2d   %4dms\n\x00" as *const u8 as
                *const std::os::raw::c_char,
            ltests - ts_3 - (lfails - fs_3),
            lfails - fs_3,
            clock().wrapping_sub(start_3).wrapping_mul(1000).wrapping_div(1000000) as i32,
        );
    }
    let ts_4 = unsafe { ltests };
    let fs_4 = unsafe { lfails };
    let start_4 = unsafe { clock() };
    unsafe {
        printf(
            b"\t%-14s\x00" as *const u8 as *const std::os::raw::c_char,
            b"train xor\x00" as *const u8 as *const std::os::raw::c_char,
        );
    }
    unsafe { train_xor() };
    unsafe {
        printf(
            b"pass:%2d   fail:%2d   %4dms\n\x00" as *const u8 as
                *const std::os::raw::c_char,
            ltests - ts_4 - (lfails - fs_4),
            lfails - fs_4,
            clock().wrapping_sub(start_4).wrapping_mul(1000).wrapping_div(1000000) as i32,
        );
    }
    let ts_5 = unsafe { ltests };
    let fs_5 = unsafe { lfails };
    let start_5 = unsafe { clock() };
    unsafe {
        printf(
            b"\t%-14s\x00" as *const u8 as *const std::os::raw::c_char,
            b"persist\x00" as *const u8 as *const std::os::raw::c_char,
        );
    }
    unsafe { persist() };
    unsafe {
        printf(
            b"pass:%2d   fail:%2d   %4dms\n\x00" as *const u8 as
                *const std::os::raw::c_char,
            ltests - ts_5 - (lfails - fs_5),
            lfails - fs_5,
            clock().wrapping_sub(start_5).wrapping_mul(1000).wrapping_div(1000000) as i32,
        );
    }
    let ts_6 = unsafe { ltests };
    let fs_6 = unsafe { lfails };
    let start_6 = unsafe { clock() };
    unsafe {
        printf(
            b"\t%-14s\x00" as *const u8 as *const std::os::raw::c_char,
            b"copy\x00" as *const u8 as *const std::os::raw::c_char,
        );
    }
    copy();
    unsafe {
        printf(
            b"pass:%2d   fail:%2d   %4dms\n\x00" as *const u8 as
                *const std::os::raw::c_char,
            ltests - ts_6 - (lfails - fs_6),
            lfails - fs_6,
            clock().wrapping_sub(start_6).wrapping_mul(1000).wrapping_div(1000000) as i32,
        );
    }
    let ts_7 = unsafe { ltests };
    let fs_7 = unsafe { lfails };
    let start_7 = unsafe { clock() };
    unsafe {
        printf(
            b"\t%-14s\x00" as *const u8 as *const std::os::raw::c_char,
            b"sigmoid\x00" as *const u8 as *const std::os::raw::c_char,
        );
    }
    sigmoid();
    unsafe {
        printf(
            b"pass:%2d   fail:%2d   %4dms\n\x00" as *const u8 as
                *const std::os::raw::c_char,
            ltests - ts_7 - (lfails - fs_7),
            lfails - fs_7,
            clock().wrapping_sub(start_7).wrapping_mul(1000).wrapping_div(1000000) as i32,
        );
    }
    if unsafe { lfails } == 0 {
        unsafe {
            printf(
                b"ALL TESTS PASSED (%d/%d)\n\x00" as *const u8 as
                    *const std::os::raw::c_char,
                ltests,
                ltests,
            );
        }
    } else {
        unsafe {
            printf(
                b"SOME TESTS FAILED (%d/%d)\n\x00" as *const u8 as
                    *const std::os::raw::c_char,
                ltests - lfails,
                ltests,
            );
        }
    }
    unsafe { (lfails != 0) as i32 }
}
pub fn main() {
    let mut args: Vec<*mut std::os::raw::c_char> = Vec::new();
    for arg in ::std::env::args() {
        args.push(::std::ffi::CString::new(arg).expect("Failed to convert argument into CString.").into_raw());
    };
    args.push(::std::ptr::null_mut());
    let return_code = unsafe {
        main_0((args.len() - 1) as std::os::raw::c_int,
                                    args.as_mut_ptr() as
                                        *mut *mut std::os::raw::c_char)
    };
    std::process::exit(return_code as i32);
}
