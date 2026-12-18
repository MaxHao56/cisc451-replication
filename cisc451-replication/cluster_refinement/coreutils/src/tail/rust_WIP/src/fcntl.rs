use ::libc;
extern "C" {
    fn fcntl(__fd: libc::c_int, __cmd: libc::c_int, _: ...) -> libc::c_int;
    fn __errno_location() -> *mut libc::c_int;
    fn close(__fd: libc::c_int) -> libc::c_int;
}
pub type __builtin_va_list = __va_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list {
    pub __stack: *mut libc::c_void,
    pub __gr_top: *mut libc::c_void,
    pub __vr_top: *mut libc::c_void,
    pub __gr_offs: libc::c_int,
    pub __vr_offs: libc::c_int,
}
pub type va_list = __builtin_va_list;
#[no_mangle]
pub unsafe extern "C" fn rpl_fcntl(
    fd: i32,
    action: i32,
    mut args: ...
) -> i32 {
    let mut arg: ::core::ffi::VaListImpl;
    let mut result: i32 = -1;
    arg = args.clone();
    match action {
        0 => {
            let target: i32 = arg.arg::<i32>();
            result = rpl_fcntl_DUPFD(fd, target);
        }
        1030 => {
            let target_0: i32 = arg.arg::<i32>();
            result = rpl_fcntl_DUPFD_CLOEXEC(fd, target_0);
        }
        _ => {
            let mut current_block_7: u64;
            match action {
                1 => {
                    current_block_7 = 4046302689674688614;
                }
                3 => {
                    current_block_7 = 4046302689674688614;
                }
                1025 => {
                    current_block_7 = 6453289516101043606;
                }
                9 => {
                    current_block_7 = 13722137258147953758;
                }
                1032 => {
                    current_block_7 = 12766345184754617216;
                }
                1034 => {
                    current_block_7 = 6940526744265269810;
                }
                11 => {
                    current_block_7 = 7022052692272556539;
                }
                1033 => {
                    current_block_7 = 8871774344836507656;
                }
                0 => {
                    current_block_7 = 8871774344836507656;
                }
                1030 => {
                    current_block_7 = 5351856672558463576;
                }
                1026 => {
                    current_block_7 = 9332010126091029806;
                }
                2 => {
                    current_block_7 = 17966572639739034653;
                }
                4 => {
                    current_block_7 = 15280576717888187136;
                }
                8 => {
                    current_block_7 = 12013198723313890981;
                }
                1031 => {
                    current_block_7 = 12013198723313890981;
                }
                1024 | 10 => {
                    current_block_7 = 14034191772621753005;
                }
                _ => {
                    let p: *mut libc::c_void = arg.arg::<*mut libc::c_void>();
                    result = fcntl(fd, action, p);
                    current_block_7 = 7175849428784450219;
                }
            }
            match current_block_7 {
                4046302689674688614 => {
                    current_block_7 = 6453289516101043606;
                }
                8871774344836507656 => {
                    current_block_7 = 5351856672558463576;
                }
                12013198723313890981 => {
                    current_block_7 = 14034191772621753005;
                }
                _ => {}
            }
            match current_block_7 {
                6453289516101043606 => {
                    current_block_7 = 13722137258147953758;
                }
                5351856672558463576 => {
                    current_block_7 = 9332010126091029806;
                }
                _ => {}
            }
            match current_block_7 {
                13722137258147953758 => {
                    current_block_7 = 12766345184754617216;
                }
                9332010126091029806 => {
                    current_block_7 = 17966572639739034653;
                }
                _ => {}
            }
            match current_block_7 {
                12766345184754617216 => {
                    current_block_7 = 6940526744265269810;
                }
                17966572639739034653 => {
                    current_block_7 = 15280576717888187136;
                }
                _ => {}
            }
            match current_block_7 {
                6940526744265269810 => {
                    current_block_7 = 7022052692272556539;
                }
                15280576717888187136 => {
                    current_block_7 = 14034191772621753005;
                }
                _ => {}
            }
            match current_block_7 {
                7022052692272556539 => {
                    result = fcntl(fd, action, 0);
                }
                14034191772621753005 => {
                    let x: i32 = arg.arg::<i32>();
                    result = fcntl(fd, action, x);
                }
                _ => {}
            }
        }
    }
    return result;
}
unsafe fn rpl_fcntl_DUPFD(fd: i32, target: i32) -> i32 {
    fcntl(fd, 0, target)
}
static mut have_dupfd_cloexec: libc::c_int = 0;
unsafe fn rpl_fcntl_DUPFD_CLOEXEC(fd: i32, target: i32) -> i32 {
    let mut result: i32;
    if 0 <= have_dupfd_cloexec {
        result = fcntl(fd, 1030, target);
        if 0 <= result || *__errno_location() != 22 {
            have_dupfd_cloexec = 1;
        } else {
            result = rpl_fcntl_DUPFD(fd, target);
            if result >= 0 {
                have_dupfd_cloexec = -1;
            }
        }
    } else {
        result = rpl_fcntl_DUPFD(fd, target);
    }
    if 0 <= result && have_dupfd_cloexec == -1 {
        let flags: i32 = fcntl(result, 1, 0);
        if flags < 0
            || fcntl(result, 2, flags | 1) == -1
        {
            let saved_errno: i32 = *__errno_location();
            close(result);
            *__errno_location() = saved_errno;
            result = -1;
        }
    }
    result
}
unsafe extern "C" fn run_static_initializers() {
    have_dupfd_cloexec = if 0 != 0 {
        -1
    } else {
        0
    };
}
#[used]
#[cfg_attr(target_os = "linux", link_section = ".init_array")]
#[cfg_attr(target_os = "windows", link_section = ".CRT$XIB")]
#[cfg_attr(target_os = "macos", link_section = "__DATA,__mod_init_func")]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [run_static_initializers];
