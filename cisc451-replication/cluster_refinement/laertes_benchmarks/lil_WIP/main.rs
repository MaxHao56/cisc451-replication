
extern "C" {
    pub type __sFILEX;
    
    
    
    
    #[no_mangle]
    static mut __stdinp: *mut FILE;
    #[no_mangle]
    static mut __stderrp: *mut FILE;
    #[no_mangle]
    fn fgetc(_: *mut FILE) -> std::os::raw::c_int;
    #[no_mangle]
    fn fgets(_: *mut std::os::raw::c_char, _: std::os::raw::c_int, _: *mut FILE)
     -> *mut std::os::raw::c_char;
    #[no_mangle]
    fn fprintf(_: *mut FILE, _: *const std::os::raw::c_char, _: ...) -> std::os::raw::c_int;
    #[no_mangle]
    fn fread(_: *mut std::os::raw::c_void, _: std::os::raw::c_ulong, _: std::os::raw::c_ulong,
             _: *mut FILE) -> std::os::raw::c_ulong;
    #[no_mangle]
    fn printf(_: *const std::os::raw::c_char, _: ...) -> std::os::raw::c_int;
    #[no_mangle]
    fn sprintf(_: *mut std::os::raw::c_char, _: *const std::os::raw::c_char, _: ...)
     -> std::os::raw::c_int;
    #[no_mangle]
    fn pclose(_: *mut FILE) -> std::os::raw::c_int;
    #[no_mangle]
    fn popen(_: *const std::os::raw::c_char, _: *const std::os::raw::c_char) -> *mut FILE;
    #[no_mangle]
    fn malloc(_: std::os::raw::c_ulong) -> *mut std::os::raw::c_void;
    #[no_mangle]
    fn free(_: *mut std::os::raw::c_void);
    #[no_mangle]
    fn realloc(_: *mut std::os::raw::c_void, _: std::os::raw::c_ulong) -> *mut std::os::raw::c_void;
    #[no_mangle]
    fn memcpy(_: *mut std::os::raw::c_void, _: *const std::os::raw::c_void, _: std::os::raw::c_ulong)
     -> *mut std::os::raw::c_void;
    #[no_mangle]
    fn strlen(_: *const std::os::raw::c_char) -> std::os::raw::c_ulong;
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
    
}
pub use crate::lil::lil_alloc_list;
pub use crate::lil::lil_alloc_string;
pub use crate::lil::lil_callback;
pub use crate::lil::lil_error;
pub use crate::lil::lil_free;
pub use crate::lil::lil_free_list;
pub use crate::lil::lil_free_value;
pub use crate::lil::lil_list_append;
pub use crate::lil::lil_list_to_value;
pub use crate::lil::lil_new;
pub use crate::lil::lil_parse;
pub use crate::lil::lil_register;
pub use crate::lil::lil_set_var;
pub use crate::lil::lil_to_integer;
pub use crate::lil::lil_to_string;
pub use crate::lil::_lil_list_t;
pub use crate::lil::_lil_t;
pub use crate::lil::_lil_value_t;
pub use crate::lil::_lil_var_t;
pub use crate::lil::__int64_t;
pub use crate::lil::__darwin_size_t;
pub type __darwin_ssize_t = std::os::raw::c_long;
pub use crate::lil::__darwin_off_t;
pub use crate::lil::size_t;
pub use crate::lil::int64_t;
pub type ssize_t = __darwin_ssize_t;
pub use crate::lil::fpos_t;
// #[derive(Copy, Clone)]

pub use crate::lil::__sbuf;
// #[derive(Copy, Clone)]

pub use crate::lil::__sFILE;
pub use crate::lil::FILE;
pub use crate::lil::lilint_t;
pub use crate::lil::lil_value_t;
pub use crate::lil::lil_var_t;
pub use crate::lil::lil_list_t;
pub use crate::lil::lil_t;
pub use crate::lil::lil_func_proc_t;
pub use crate::lil::lil_callback_proc_t;
/*
 * LIL - Little Interpreted Language
 * Copyright (C) 2010 Kostas Michalopoulos
 *
 * This software is provided 'as-is', without any express or implied
 * warranty.  In no event will the authors be held liable for any damages
 * arising from the use of this software.
 *
 * Permission is granted to anyone to use this software for any purpose,
 * including commercial applications, and to alter it and redistribute it
 * freely, subject to the following restrictions:
 *
 * 1. The origin of this software must not be misrepresented; you must not
 *    claim that you wrote the original software. If you use this software
 *    in a product, an acknowledgment in the product documentation would be
 *    appreciated but is not required.
 * 2. Altered source versions must be plainly marked as such, and must not be
 *    misrepresented as being the original software.
 * 3. This notice may not be removed or altered from any source distribution.
 *
 * Kostas Michalopoulos <badsector@runtimelegend.com>
 */
static mut running: std::os::raw::c_int = 1 as std::os::raw::c_int;
static mut exit_code: std::os::raw::c_int = 0 as std::os::raw::c_int;
unsafe extern "C" fn do_exit(mut lil: lil_t, mut val: lil_value_t) {
    running = 0 as std::os::raw::c_int;
    exit_code = lil_to_integer(val) as std::os::raw::c_int;
}
unsafe extern "C" fn do_system(argc: size_t, argv: *mut *mut std::os::raw::c_char) -> *mut std::os::raw::c_char {
    use std::ffi::CStr;

    if argc == 0 {
        return std::ptr::null_mut();
    }

    let mut cmd = Vec::new();
    for i in 0..argc {
        let arg = CStr::from_ptr(*argv.offset(i as isize)).to_bytes();
        if i > 0 {
            cmd.push(b' ');
        }
        cmd.extend_from_slice(arg);
    }
    cmd.push(0);

    let cmd_ptr = cmd.as_ptr() as *const i8;

    let p = popen(cmd_ptr as *mut i8, b"r\x00" as *const u8 as *const i8);

    if p.is_null() {
        return std::ptr::null_mut();
    }

    let mut retval = Vec::new();
    let mut buff: [i8; 1024] = [0; 1024];

    loop {
        let bytes = fread(
            buff.as_mut_ptr() as *mut std::ffi::c_void,
            1,
            1024,
            p,
        );

        if bytes == 0 {
            break;
        }

        retval.extend_from_slice(&buff[..bytes as usize]);
    }

    pclose(p);

    retval.push(0);
    let mut result = retval.into_boxed_slice();
    let result_ptr = result.as_mut_ptr();
    std::mem::forget(result);
    result_ptr as *mut i8
}
unsafe extern "C" fn fnc_writechar(mut lil: lil_t, mut argc: size_t,
                                   mut argv: *mut lil_value_t)
 -> lil_value_t {
    if argc == 0 { return 0 as lil_value_t }
    let char_code = lil_to_integer(*argv.offset(0 as std::os::raw::c_int as isize)) as i8 as u8;
    print!("{}", char::from(char_code));
    0 as lil_value_t
}
unsafe extern "C" fn fnc_system(mut lil: lil_t, mut argc: size_t,
                                mut argv: *mut lil_value_t) -> lil_value_t {
    use std::convert::TryInto;

    if argc == 0 { return 0 as lil_value_t }

    let mut sargv: Vec<*mut i8> = Vec::with_capacity((argc + 1).try_into().unwrap());
    for i in 0..argc {
        let arg = lil_to_string(*argv.offset(i as isize));
        sargv.push(arg as *mut i8);
    }
    sargv.push(std::ptr::null_mut());

    let rv = do_system(argc, sargv.as_mut_ptr() as *mut *mut std::os::raw::c_char);

    let r = if !rv.is_null() {
        let result = lil_alloc_string(rv);
        free(rv as *mut std::ffi::c_void);
        result
    } else {
        0 as lil_value_t
    };

    r
}
unsafe extern "C" fn fnc_readline(lil: lil_t, argc: u64, argv: *mut lil_value_t) -> lil_value_t {
    use std::convert::TryInto;
    let mut len: usize = 0;
    let mut size: usize = 64;
    let mut buffer: *mut std::os::raw::c_char;
    buffer = malloc(size.try_into().unwrap()) as *mut std::os::raw::c_char;
    let mut ch: std::os::raw::c_schar = 0;
    let mut retval: lil_value_t = 0 as *mut _lil_value_t;
    loop {
        ch = fgetc(__stdinp) as std::os::raw::c_schar;
        if ch as std::os::raw::c_int == -1 {
            break;
        }
        if ch as std::os::raw::c_int == '\r' as i32 {
            continue;
        }
        if ch as std::os::raw::c_int == '\n' as i32 {
            break;
        }
        if len >= size {
            size = size.wrapping_add(64);
            buffer = realloc(buffer as *mut std::os::raw::c_void, size.try_into().unwrap()) as *mut std::os::raw::c_char;
        }
        *buffer.offset(len as isize) = ch as std::os::raw::c_char;
        len = len.wrapping_add(1);
    }
    buffer = realloc(buffer as *mut std::os::raw::c_void, len.wrapping_add(1).try_into().unwrap()) as *mut std::os::raw::c_char;
    *buffer.offset(len as isize) = 0;
    retval = lil_alloc_string(buffer);
    free(buffer as *mut std::os::raw::c_void);
    retval
}
fn repl() -> i32 {
    unsafe {
        let mut buffer: [i8; 16384] = [0; 16384];
        let mut lil = lil_new();

        lil_register(
            lil,
            b"writechar\x00".as_ptr() as *const i8,
            Some(fnc_writechar),
        );
        lil_register(
            lil,
            b"system\x00".as_ptr() as *const i8,
            Some(fnc_system),
        );
        lil_register(
            lil,
            b"readline\x00".as_ptr() as *const i8,
            Some(fnc_readline),
        );

        printf(
            b"Little Interpreted Language Interactive Shell\n\x00".as_ptr() as *const i8,
        );

        lil_callback(
            lil,
            0,
            Some(std::mem::transmute(do_exit as unsafe extern "C" fn(_: lil_t, _: lil_value_t) -> ())),
        );

        while running != 0 {
            let mut result: lil_value_t = std::ptr::null_mut();
            let mut strres: *const i8 = std::ptr::null();
            let mut err_msg: *const i8 = std::ptr::null();
            let mut pos: usize = 0;

            buffer[0] = 0;
            printf(b"# \x00".as_ptr() as *const i8);
            if fgets(buffer.as_mut_ptr(), 16384, __stdinp).is_null() {
                break;
            }

            result = lil_parse(lil, buffer.as_mut_ptr(), 0, 0);
            strres = lil_to_string(result);

            if *strres.offset(0) != 0 {
                printf(b"%s\n\x00".as_ptr() as *const i8, strres);
            }

            lil_free_value(result);

            if lil_error(lil, &mut err_msg, &mut pos as *mut usize as *mut u64) != 0 {
                printf(b"error at %i: %s\n\x00".as_ptr() as *const i8, pos as i32, err_msg);
            }
        }

        lil_free(lil);
        exit_code
    }
}
fn nonint(argc: i32, argv: *mut *const i8) -> i32 {
    unsafe {
        let mut lil = lil_new();
        let filename = *argv.offset(1);
        let mut err_msg: *const i8 = std::ptr::null();
        let mut pos: usize = 0;
        let mut arglist = lil_alloc_list();
        let mut args: lil_value_t = std::ptr::null_mut();
        let mut result: lil_value_t = std::ptr::null_mut();
        let mut tmpcode: *mut i8 = std::ptr::null_mut();
        let mut i: i32 = 0;

        lil_register(
            lil,
            b"writechar\x00".as_ptr() as *const i8,
            Some(fnc_writechar),
        );
        lil_register(
            lil,
            b"system\x00".as_ptr() as *const i8,
            Some(fnc_system),
        );

        i = 2;
        while i < argc {
            lil_list_append(arglist, lil_alloc_string(*argv.offset(i as isize)));
            i += 1;
        }

        args = lil_list_to_value(arglist, 1);
        lil_free_list(arglist);
        lil_set_var(lil, b"argv\x00".as_ptr() as *const i8, args, 0);
        lil_free_value(args);

        tmpcode = malloc(strlen(filename).wrapping_add(256)) as *mut i8;
        sprintf(
            tmpcode,
            b"set __lilmain:code__ [read {%s}]\nif [streq $__lilmain:code__ \'\'] {print There is no code in the file or the file does not exist} {eval $__lilmain:code__}\n\x00".as_ptr()
                as *const i8,
            filename,
        );

        result = lil_parse(lil, tmpcode, 0, 1);
        free(tmpcode as *mut std::ffi::c_void);
        lil_free_value(result);

        if lil_error(lil, &mut err_msg, &mut pos as *mut usize as *mut u64) != 0 {
            fprintf(
                __stderrp,
                b"lil: error at %i: %s\n\x00".as_ptr() as *const i8,
                pos as i32,
                err_msg,
            );
        }

        lil_free(lil);
        exit_code
    }
}
fn main_0(argc: i32, argv: *mut *const i8) -> i32 {
    if argc < 2 {
        repl()
    } else {
        nonint(argc, argv)
    }
}
pub fn main() {
    let args: Vec<String> = std::env::args().collect();
    let c_args: Vec<std::ffi::CString> = args.iter().map(|arg| std::ffi::CString::new(arg.clone()).expect("Failed to convert argument into CString.")).collect();
    let arg_ptrs: Vec<*const i8> = c_args.iter().map(|arg| arg.as_ptr()).collect();

    let return_code = main_0(args.len() as i32, arg_ptrs.as_ptr() as *mut *const i8);
    std::process::exit(return_code as i32);
}
