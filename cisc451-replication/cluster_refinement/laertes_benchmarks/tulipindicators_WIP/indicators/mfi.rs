
extern "C" {
    
    fn __assert_rtn(_: *const std::os::raw::c_char, _: *const std::os::raw::c_char,
                    _: std::os::raw::c_int, _: *const std::os::raw::c_char) -> !;
    
    
    
    
}
pub use crate::utils::buffer::ti_buffer_free;
pub use crate::utils::buffer::ti_buffer_new;
// #[derive(Copy, Clone)]

pub type ti_buffer = crate::indicators::cci::ti_buffer;
#[no_mangle]
pub unsafe extern "C" fn ti_mfi_start(options: *const f64) -> i32 {
    unsafe { *options as i32 }
}
#[no_mangle]
pub unsafe extern "C" fn ti_mfi(
    size: i32,
    inputs: *const *const f64,
    options: *const f64,
    outputs: *const *mut f64,
) -> i32 {
    let high = unsafe { *inputs.offset(0) };
    let low = unsafe { *inputs.offset(1) };
    let close = unsafe { *inputs.offset(2) };
    let volume = unsafe { *inputs.offset(3) };
    let period = unsafe { *options.offset(0) as i32 };

    if period < 1 {
        return 1;
    }
    if size <= ti_mfi_start(options) {
        return 0;
    }

    let mut output = unsafe { *outputs.offset(0) };
    let mut ytyp = unsafe {
        (*high.offset(0) + *low.offset(0) + *close.offset(0)) * (1.0 / 3.0)
    };

    let mut up = ti_buffer_new(period);
    let mut down = ti_buffer_new(period);

    for i in 1..size {
        let typ = unsafe {
            (*high.offset(i as isize) + *low.offset(i as isize) + *close.offset(i as isize)) * (1.0 / 3.0)
        };
        let bar = typ * unsafe { *volume.offset(i as isize) };

        if typ > ytyp {
            if unsafe { (*up).pushes >= (*up).size } {
                unsafe {
                    (*up).sum -= *(*up).vals.as_mut_ptr().offset((*up).index as isize);
                }
            }
            unsafe {
                (*up).sum += bar;
                *(*up).vals.as_mut_ptr().offset((*up).index as isize) = bar;
                (*up).pushes += 1;
                (*up).index += 1;
                if (*up).index >= (*up).size {
                    (*up).index = 0;
                }
            }

            if unsafe { (*down).pushes >= (*down).size } {
                unsafe {
                    (*down).sum -= *(*down).vals.as_mut_ptr().offset((*down).index as isize);
                }
            }
            unsafe {
                (*down).sum += 0.0;
                *(*down).vals.as_mut_ptr().offset((*down).index as isize) = 0.0;
                (*down).pushes += 1;
                (*down).index += 1;
                if (*down).index >= (*down).size {
                    (*down).index = 0;
                }
            }
        } else if typ < ytyp {
            if unsafe { (*down).pushes >= (*down).size } {
                unsafe {
                    (*down).sum -= *(*down).vals.as_mut_ptr().offset((*down).index as isize);
                }
            }
            unsafe {
                (*down).sum += bar;
                *(*down).vals.as_mut_ptr().offset((*down).index as isize) = bar;
                (*down).pushes += 1;
                (*down).index += 1;
                if (*down).index >= (*down).size {
                    (*down).index = 0;
                }
            }

            if unsafe { (*up).pushes >= (*up).size } {
                unsafe {
                    (*up).sum -= *(*up).vals.as_mut_ptr().offset((*up).index as isize);
                }
            }
            unsafe {
                (*up).sum += 0.0;
                *(*up).vals.as_mut_ptr().offset((*up).index as isize) = 0.0;
                (*up).pushes += 1;
                (*up).index += 1;
                if (*up).index >= (*up).size {
                    (*up).index = 0;
                }
            }
        } else {
            if unsafe { (*up).pushes >= (*up).size } {
                unsafe {
                    (*up).sum -= *(*up).vals.as_mut_ptr().offset((*up).index as isize);
                }
            }
            unsafe {
                (*up).sum += 0.0;
                *(*up).vals.as_mut_ptr().offset((*up).index as isize) = 0.0;
                (*up).pushes += 1;
                (*up).index += 1;
                if (*up).index >= (*up).size {
                    (*up).index = 0;
                }
            }

            if unsafe { (*down).pushes >= (*down).size } {
                unsafe {
                    (*down).sum -= *(*down).vals.as_mut_ptr().offset((*down).index as isize);
                }
            }
            unsafe {
                (*down).sum += 0.0;
                *(*down).vals.as_mut_ptr().offset((*down).index as isize) = 0.0;
                (*down).pushes += 1;
                (*down).index += 1;
                if (*down).index >= (*down).size {
                    (*down).index = 0;
                }
            }
        }

        ytyp = typ;

        if i >= period {
            unsafe {
                *output = (*up).sum / ((*up).sum + (*down).sum) * 100.0;
                output = output.offset(1);
            }
        }
    }

    ti_buffer_free(up);
    ti_buffer_free(down);

    if unsafe { output.offset_from(*outputs.offset(0)) } != (size - ti_mfi_start(options)) as isize {
        assert!(false, "output - outputs[0] == size - ti_mfi_start(options)");
    }

    0
}
