
extern "C" {
    #[no_mangle]
    fn printf(_: *const std::os::raw::c_char, _: ...) -> std::os::raw::c_int;
    #[no_mangle]
    fn rand() -> std::os::raw::c_int;
    #[no_mangle]
    fn pow(_: std::os::raw::c_double, _: std::os::raw::c_double) -> std::os::raw::c_double;
    
    
    
    
    
    
    
    
    
    
}
pub use crate::genann::genann_copy;
pub use crate::genann::genann_free;
pub use crate::genann::genann_init;
pub use crate::genann::genann_randomize;
pub use crate::genann::genann_run;
pub type genann_actfun = crate::example1::genann_actfun;
// #[derive(Copy, Clone)]

pub type genann = crate::example1::genann;
use std::convert::TryInto;

fn main_0(argc: i32, argv: *mut *mut i8) -> i32 {
    unsafe {
        printf(b"GENANN example 2.\n\x00" as *const u8 as *const i8);
        printf(b"Train a small ANN to the XOR function using random search.\n\x00"
                   as *const u8 as *const i8);
        /* Input and expected out data for the XOR function. */
        let input: [[f64; 2]; 4] =
            [[0.0, 0.0],
             [0.0, 1.0],
             [1.0, 0.0],
             [1.0, 1.0]];
        let output: [f64; 4] =
            [0.0,
             1.0,
             1.0,
             0.0];
        let mut i: i32 = 0;
        /* New network with 2 inputs,
         * 1 hidden layer of 2 neurons,
         * and 1 output. */
        let mut ann: *mut genann =
            genann_init(2, 1, 2,
                        1);
        let mut err: f64 = 0.0;
        let mut last_err: f64 = 1000.0;
        let mut count: i32 = 0;
        loop {
            count += 1;
            if count % 1000 == 0 {
                /* We're stuck, start over. */
                genann_randomize(ann);
            }
            let mut save: *mut genann = genann_copy(ann);
            /* Take a random guess at the ANN weights. */
            i = 0;
            while i < (*ann).total_weights {
                *(*ann).weight.offset(i as isize) +=
                    rand() as f64 / 0x7fffffff as f64 - 0.5;
                i += 1;
            }
            /* See how we did. */
            err = 0.0;
            err +=
                pow(*genann_run(ann, input[0 as usize].as_ptr()) -
                        output[0 as usize], 2.0);
            err +=
                pow(*genann_run(ann, input[1 as usize].as_ptr()) -
                        output[1 as usize], 2.0);
            err +=
                pow(*genann_run(ann, input[2 as usize].as_ptr()) -
                        output[2 as usize], 2.0);
            err +=
                pow(*genann_run(ann, input[3 as usize].as_ptr()) -
                        output[3 as usize], 2.0);
            /* Keep these weights if they're an improvement. */
            if err < last_err {
                genann_free(save);
                last_err = err;
            } else {
                genann_free(ann);
                ann = save;
            }
            if !(err > 0.01) {
                break;
            }
        }
        printf(b"Finished in %d loops.\n\x00" as *const u8 as *const i8,
               count);
        /* Run the network and see what it predicts. */
        printf(b"Output for [%1.f, %1.f] is %1.f.\n\x00" as *const u8 as
                   *const i8,
               input[0 as usize][0 as usize],
               input[0 as usize][1 as usize],
               *genann_run(ann, input[0 as usize].as_ptr()));
        printf(b"Output for [%1.f, %1.f] is %1.f.\n\x00" as *const u8 as
                   *const i8,
               input[1 as usize][0 as usize],
               input[1 as usize][1 as usize],
               *genann_run(ann, input[1 as usize].as_ptr()));
        printf(b"Output for [%1.f, %1.f] is %1.f.\n\x00" as *const u8 as
                   *const i8,
               input[2 as usize][0 as usize],
               input[2 as usize][1 as usize],
               *genann_run(ann, input[2 as usize].as_ptr()));
        printf(b"Output for [%1.f, %1.f] is %1.f.\n\x00" as *const u8 as
                   *const i8,
               input[3 as usize][0 as usize],
               input[3 as usize][1 as usize],
               *genann_run(ann, input[3 as usize].as_ptr()));
        genann_free(ann);
        0
    }
}
pub fn main() {
    let args: Vec<String> = std::env::args().collect();
    let argc = args.len() as i32;
    let argv: Vec<*mut i8> = args
        .iter()
        .map(|arg| std::ffi::CString::new(arg.clone()).unwrap().into_raw())
        .collect();
    let argv_ptr = argv.as_ptr() as *mut *mut i8;
    let exit_code = main_0(argc, argv_ptr);

    // Manually free the allocated CStrings
    for ptr in argv {
        unsafe {
            if !ptr.is_null() {
                let _ = std::ffi::CString::from_raw(ptr);
            }
        }
    }

    std::process::exit(exit_code);
}
