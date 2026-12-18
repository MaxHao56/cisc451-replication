
extern "C" {
    
    #[no_mangle]
    static mut __stderrp: *mut FILE;
    #[no_mangle]
    fn fclose(_: *mut FILE) -> std::os::raw::c_int;
    #[no_mangle]
    fn fflush(_: *mut FILE) -> std::os::raw::c_int;
    #[no_mangle]
    fn fopen(_: *const std::os::raw::c_char, _: *const std::os::raw::c_char) -> *mut FILE;
    #[no_mangle]
    fn fprintf(_: *mut FILE, _: *const std::os::raw::c_char, _: ...) -> std::os::raw::c_int;
    #[no_mangle]
    fn getc(_: *mut FILE) -> std::os::raw::c_int;
    #[no_mangle]
    fn perror(_: *const std::os::raw::c_char);
    #[no_mangle]
    fn putc(_: std::os::raw::c_int, _: *mut FILE) -> std::os::raw::c_int;
    #[no_mangle]
    fn sprintf(_: *mut std::os::raw::c_char, _: *const std::os::raw::c_char, _: ...)
     -> std::os::raw::c_int;
    #[no_mangle]
    fn __error() -> *mut std::os::raw::c_int;
    #[no_mangle]
    fn malloc(_: std::os::raw::c_ulong) -> *mut std::os::raw::c_void;
    #[no_mangle]
    fn free(_: *mut std::os::raw::c_void);
    #[no_mangle]
    fn exit(_: std::os::raw::c_int) -> !;
    #[no_mangle]
    fn strcat(_: *mut std::os::raw::c_char, _: *const std::os::raw::c_char)
     -> *mut std::os::raw::c_char;
    #[no_mangle]
    fn strcpy(_: *mut std::os::raw::c_char, _: *const std::os::raw::c_char)
     -> *mut std::os::raw::c_char;
    #[no_mangle]
    fn strlen(_: *const std::os::raw::c_char) -> std::os::raw::c_ulong;
    #[no_mangle]
    fn strncpy(_: *mut std::os::raw::c_char, _: *const std::os::raw::c_char, _: std::os::raw::c_ulong)
     -> *mut std::os::raw::c_char;
    #[no_mangle]
    fn strrchr(_: *const std::os::raw::c_char, _: std::os::raw::c_int) -> *mut std::os::raw::c_char;
}
pub use crate::blocksort::__sFILEX;
pub type __int64_t = crate::blocksort::__int64_t;
pub type __darwin_off_t = crate::blocksort::__darwin_off_t;
pub type fpos_t = crate::blocksort::fpos_t;
// #[derive(Copy, Clone)]

pub type __sbuf = crate::blocksort::__sbuf;
// #[derive(Copy, Clone)]

pub type __sFILE = crate::blocksort::__sFILE;
pub type FILE = crate::blocksort::FILE;
/*-----------------------------------------------------------*/
/*--- Block recoverer program for bzip2                   ---*/
/*---                                      bzip2recover.c ---*/
/*-----------------------------------------------------------*/
/* ------------------------------------------------------------------
   This file is part of bzip2/libbzip2, a program and library for
   lossless, block-sorting data compression.

   bzip2/libbzip2 version 1.0.8 of 13 July 2019
   Copyright (C) 1996-2019 Julian Seward <jseward@acm.org>

   Please read the WARNING, DISCLAIMER and PATENTS sections in the 
   README file.

   This program is released under the terms of the license contained
   in the file LICENSE.
   ------------------------------------------------------------------ */
/* This program is a complete hack and should be rewritten properly.
	 It isn't very complicated. */
/* This program records bit locations in the file to be recovered.
   That means that if 64-bit ints are not supported, we will not
   be able to recover .bz2 files over 512MB (2^32 bits) long.
   On GNU supported platforms, we take advantage of the 64-bit
   int support to circumvent this problem.  Ditto MSVC.

   This change occurred in version 1.0.2; all prior versions have
   the 512MB limitation.
*/
pub type MaybeUInt64 = std::os::raw::c_ulonglong;
pub type UInt32 = crate::blocksort::UInt32;
pub type Int32 = crate::blocksort::Int32;
pub type UChar = crate::blocksort::UChar;
pub type Char = crate::bzip2::Char;
pub type Bool = crate::blocksort::Bool;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct BitStream {
    pub handle: *mut FILE,
    pub buffer: Int32,
    pub buffLive: Int32,
    pub mode: Char,
}
#[no_mangle]
pub static mut inFileName: [Char; 2000] = [0; 2000];
#[no_mangle]
pub static mut outFileName: [Char; 2000] = [0; 2000];
pub static mut progName: [Char; 2000] = [0; 2000];
#[no_mangle]
pub static mut bytesOut: MaybeUInt64 = 0 as std::os::raw::c_int as MaybeUInt64;
#[no_mangle]
pub static mut bytesIn: MaybeUInt64 = 0 as std::os::raw::c_int as MaybeUInt64;
/* '0' */
/*---------------------------------------------------*/
/*--- I/O errors                                  ---*/
/*---------------------------------------------------*/
/*---------------------------------------------*/
fn readError() {
    unsafe {
        fprintf(
            __stderrp,
            b"%s: I/O error reading `%s\', possible reason follows.\n\x00" as *const u8
                as *const i8,
            progName.as_mut_ptr(),
            inFileName.as_mut_ptr(),
        );
        perror(progName.as_mut_ptr());
        fprintf(
            __stderrp,
            b"%s: warning: output file(s) may be incomplete.\n\x00" as *const u8
                as *const i8,
            progName.as_mut_ptr(),
        );
        exit(1);
    }
}
/*---------------------------------------------*/
fn writeError() {
    unsafe {
        fprintf(
            __stderrp,
            b"%s: I/O error reading `%s\', possible reason follows.\n\x00" as *const u8
                as *const i8,
            progName.as_mut_ptr(),
            inFileName.as_mut_ptr(),
        );
        perror(progName.as_mut_ptr());
        fprintf(
            __stderrp,
            b"%s: warning: output file(s) may be incomplete.\n\x00" as *const u8
                as *const i8,
            progName.as_mut_ptr(),
        );
        exit(1);
    }
}
/*---------------------------------------------*/
fn mallocFail(n: i32) {
    unsafe {
        fprintf(
            __stderrp,
            b"%s: malloc failed on request for %d bytes.\n\x00" as *const u8
                as *const std::os::raw::c_char,
            progName.as_mut_ptr(),
            n,
        );
        fprintf(
            __stderrp,
            b"%s: warning: output file(s) may be incomplete.\n\x00" as *const u8
                as *const std::os::raw::c_char,
            progName.as_mut_ptr(),
        );
        exit(1);
    }
}
/*---------------------------------------------*/
fn tooManyBlocks(max_handled_blocks: i32) {
    eprintln!(
        "{}: `{}` appears to contain more than {} blocks",
        unsafe { std::ffi::CStr::from_ptr(progName.as_mut_ptr()).to_str().unwrap() },
        unsafe { std::ffi::CStr::from_ptr(inFileName.as_mut_ptr()).to_str().unwrap() },
        max_handled_blocks
    );
    eprintln!(
        "{}: and cannot be handled.  To fix, increase",
        unsafe { std::ffi::CStr::from_ptr(progName.as_mut_ptr()).to_str().unwrap() }
    );
    eprintln!(
        "{}: BZ_MAX_HANDLED_BLOCKS in bzip2recover.c, and recompile.",
        unsafe { std::ffi::CStr::from_ptr(progName.as_mut_ptr()).to_str().unwrap() }
    );
    std::process::exit(1);
}
/*---------------------------------------------*/
fn bsOpenReadStream(stream: *mut FILE) -> *mut BitStream {
    let bs: *mut BitStream = unsafe {
        malloc(std::mem::size_of::<BitStream>() as std::os::raw::c_ulong) as *mut BitStream
    };
    if bs.is_null() {
        mallocFail(unsafe { std::mem::size_of::<BitStream>() as std::os::raw::c_ulong as i32 });
    }
    unsafe {
        (*bs).handle = stream;
        (*bs).buffer = 0;
        (*bs).buffLive = 0;
        (*bs).mode = 'r' as i32 as i8;
    }
    bs
}
/*---------------------------------------------*/
fn bsOpenWriteStream(stream: *mut FILE) -> *mut BitStream {
    let bs: *mut BitStream = unsafe {
        malloc(std::mem::size_of::<BitStream>() as std::os::raw::c_ulong) as *mut BitStream
    };
    if bs.is_null() {
        mallocFail(unsafe { std::mem::size_of::<BitStream>() as std::os::raw::c_ulong as i32 });
    }
    unsafe {
        (*bs).handle = stream;
        (*bs).buffer = 0;
        (*bs).buffLive = 0;
        (*bs).mode = 'w' as i32 as i8;
    }
    bs
}
/*---------------------------------------------*/
unsafe extern "C" fn bsPutBit(mut bs: *mut BitStream, mut bit: Int32) {
    if (*bs).buffLive == 8 as std::os::raw::c_int {
        let mut retVal: Int32 =
            putc((*bs).buffer as UChar as std::os::raw::c_int, (*bs).handle);
        if retVal == -(1 as std::os::raw::c_int) { writeError(); }
        bytesOut = bytesOut.wrapping_add(1);
        (*bs).buffLive = 1 as std::os::raw::c_int;
        (*bs).buffer = bit & 0x1 as std::os::raw::c_int
    } else {
        (*bs).buffer =
            (*bs).buffer << 1 as std::os::raw::c_int | bit & 0x1 as std::os::raw::c_int;
        (*bs).buffLive += 1
    };
}
/*---------------------------------------------*/
/*--
   Returns 0 or 1, or 2 to indicate EOF.
--*/
unsafe extern "C" fn bsGetBit(mut bs: *mut BitStream) -> Int32 {
    if (*bs).buffLive > 0 as std::os::raw::c_int {
        (*bs).buffLive -= 1;
        return (*bs).buffer >> (*bs).buffLive & 0x1 as std::os::raw::c_int
    } else {
        let mut retVal: Int32 = getc((*bs).handle);
        if retVal == -(1 as std::os::raw::c_int) {
            if *__error() != 0 as std::os::raw::c_int { readError(); }
            return 2 as std::os::raw::c_int
        }
        (*bs).buffLive = 7 as std::os::raw::c_int;
        (*bs).buffer = retVal;
        return (*bs).buffer >> 7 as std::os::raw::c_int & 0x1 as std::os::raw::c_int
    };
}
/*---------------------------------------------*/
fn bsClose(mut bs: *mut BitStream) {
    unsafe {
        let mut retVal: i32 = 0;
        if (*bs).mode as i32 == 'w' as i32 {
            while (*bs).buffLive < 8 {
                (*bs).buffLive += 1;
                (*bs).buffer <<= 1;
            }
            retVal = putc((*bs).buffer as u8 as i32, (*bs).handle);
            if retVal == -1 {
                writeError();
            }
            bytesOut = bytesOut.wrapping_add(1);
            retVal = fflush((*bs).handle);
            if retVal == -1 {
                writeError();
            }
        }
        retVal = fclose((*bs).handle);
        if retVal == -1 {
            if (*bs).mode as i32 == 'w' as i32 {
                writeError();
            } else {
                readError();
            }
        }
        free(bs as *mut std::ffi::c_void);
    }
}
/*---------------------------------------------*/
unsafe extern "C" fn bsPutUChar(mut bs: *mut BitStream, mut c: UChar) {
    let mut i: Int32 = 0;
    i = 7 as std::os::raw::c_int;
    while i >= 0 as std::os::raw::c_int {
        bsPutBit(bs,
                 (c as UInt32 >> i & 0x1 as std::os::raw::c_int as std::os::raw::c_uint) as
                     Int32);
        i -= 1
    };
}
/*---------------------------------------------*/
unsafe extern "C" fn bsPutUInt32(mut bs: *mut BitStream, mut c: UInt32) {
    let mut i: Int32 = 0;
    i = 31 as std::os::raw::c_int;
    while i >= 0 as std::os::raw::c_int {
        bsPutBit(bs, (c >> i & 0x1 as std::os::raw::c_int as std::os::raw::c_uint) as Int32);
        i -= 1
    };
}
/*---------------------------------------------*/
unsafe extern "C" fn endsInBz2(mut name: *mut Char) -> Bool {
    let mut n: Int32 = strlen(name) as Int32;
    if n <= 4 as std::os::raw::c_int { return 0 as std::os::raw::c_int as Bool }
    return (*name.offset((n - 4 as std::os::raw::c_int) as isize) as std::os::raw::c_int ==
                '.' as i32 &&
                *name.offset((n - 3 as std::os::raw::c_int) as isize) as std::os::raw::c_int
                    == 'b' as i32 &&
                *name.offset((n - 2 as std::os::raw::c_int) as isize) as std::os::raw::c_int
                    == 'z' as i32 &&
                *name.offset((n - 1 as std::os::raw::c_int) as isize) as std::os::raw::c_int
                    == '2' as i32) as std::os::raw::c_int as Bool;
}
#[no_mangle]
pub static mut bStart: [MaybeUInt64; 50000] = [0; 50000];
#[no_mangle]
pub static mut bEnd: [MaybeUInt64; 50000] = [0; 50000];
#[no_mangle]
pub static mut rbStart: [MaybeUInt64; 50000] = [0; 50000];
#[no_mangle]
pub static mut rbEnd: [MaybeUInt64; 50000] = [0; 50000];
fn main_0(argc: i32, argv: *mut *mut i8) -> i32 {
    let mut in_file: *mut FILE = std::ptr::null_mut();
    let mut out_file: *mut FILE = std::ptr::null_mut();
    let mut bs_in: *mut BitStream = std::ptr::null_mut();
    let mut bs_wr: *mut BitStream = std::ptr::null_mut();
    let mut b: i32 = 0;
    let mut wr_block: i32 = 0;
    let mut curr_block: i32 = 0;
    let mut rb_ctr: i32 = 0;
    let mut bits_read: u64 = 0;
    let mut buff_hi: u32 = 0;
    let mut buff_lo: u32 = 0;
    let mut block_crc: u32 = 0;
    let mut p: *mut i8 = std::ptr::null_mut();

    let prog_name_len = 2000 - 1;
    let arg0 = unsafe { std::ffi::CStr::from_ptr(*argv.offset(0) as *const i8) };
    let arg0_bytes = arg0.to_bytes();
    let copy_len = std::cmp::min(prog_name_len, arg0_bytes.len());
    unsafe {
        progName[..copy_len].copy_from_slice(&arg0_bytes[..copy_len].iter().map(|&b| b as i8).collect::<Vec<_>>());
        progName[prog_name_len as usize] = 0;

        outFileName[0] = 0;
        inFileName[0] = outFileName[0];
    }

    eprintln!("bzip2recover 1.0.8: extracts blocks from damaged .bz2 files.");

    if argc != 2 {
        eprintln!("{}: usage is `{} damaged_file_name'.", unsafe { std::ffi::CStr::from_ptr(progName.as_mut_ptr()).to_str().unwrap() }, unsafe { std::ffi::CStr::from_ptr(progName.as_mut_ptr()).to_str().unwrap() });

        match std::mem::size_of::<u64>() {
            8 => {
                eprintln!("\trestrictions on size of recovered file: None");
            }
            4 => {
                eprintln!("\trestrictions on size of recovered file: 512 MB");
                eprintln!("\tto circumvent, recompile with MaybeUInt64 as an\n\tunsigned 64-bit int.");
            }
            _ => {
                eprintln!("\tsizeof(MaybeUInt64) is not 4 or 8 -- configuration error.");
            }
        }
        std::process::exit(1);
    }

    let filename = unsafe { std::ffi::CStr::from_ptr(*argv.offset(1) as *const i8).to_str().unwrap() };
    if filename.len() >= (2000 - 20) as usize {
        eprintln!("{}: supplied filename is suspiciously (>= {} chars) long.  Bye!", unsafe { std::ffi::CStr::from_ptr(progName.as_mut_ptr()).to_str().unwrap() }, filename.len());
        std::process::exit(1);
    }

    unsafe {
        inFileName[..filename.len()].copy_from_slice(&filename.as_bytes().iter().map(|&b| b as i8).collect::<Vec<_>>());
        inFileName[filename.len()] = 0;
    }

    let filename_cstr = std::ffi::CString::new(filename).unwrap();
    in_file = unsafe { fopen(filename_cstr.as_ptr(), b"rb\0".as_ptr() as *const i8) };
    if in_file.is_null() {
        eprintln!("{}: can't read `{}`", unsafe { std::ffi::CStr::from_ptr(progName.as_mut_ptr()).to_str().unwrap() }, filename);
        std::process::exit(1);
    }

    bs_in = bsOpenReadStream(in_file);

    eprintln!("{}: searching for block boundaries ...", unsafe { std::ffi::CStr::from_ptr(progName.as_mut_ptr()).to_str().unwrap() });

    bits_read = 0;
    buff_lo = 0;
    buff_hi = buff_lo;
    curr_block = 0;
    unsafe { bStart[curr_block as usize] = 0 };
    rb_ctr = 0;

    loop {
        b = unsafe { bsGetBit(bs_in) };
        bits_read = bits_read.wrapping_add(1);

        if b == 2 {
            if bits_read >= unsafe { bStart[curr_block as usize] } &&
                bits_read.wrapping_sub(unsafe { bStart[curr_block as usize] }) >= 40 {
                unsafe { bEnd[curr_block as usize] = bits_read.wrapping_sub(1) };
                if curr_block > 0 {
                    eprintln!("   block {} runs from {} to {} (incomplete)", curr_block, unsafe { bStart[curr_block as usize] }, unsafe { bEnd[curr_block as usize] });
                }
            } else {
                curr_block -= 1;
            }
            break;
        } else {
            buff_hi = buff_hi << 1 | buff_lo >> 31;
            buff_lo = buff_lo << 1 | (b & 1) as u32;

            if (buff_hi & 0xffff) == 0x3141 && buff_lo == 0x59265359 ||
                (buff_hi & 0xffff) == 0x1772 && buff_lo == 0x45385090 {
                if bits_read > 49 {
                    unsafe { bEnd[curr_block as usize] = bits_read.wrapping_sub(49) };
                } else {
                    unsafe { bEnd[curr_block as usize] = 0 };
                }

                if curr_block > 0 && unsafe { bEnd[curr_block as usize].wrapping_sub(bStart[curr_block as usize]) } >= 130 {
                    eprintln!("   block {} runs from {} to {}", rb_ctr + 1, unsafe { bStart[curr_block as usize] }, unsafe { bEnd[curr_block as usize] });
                    unsafe { rbStart[rb_ctr as usize] = bStart[curr_block as usize] };
                    unsafe { rbEnd[rb_ctr as usize] = bEnd[curr_block as usize] };
                    rb_ctr += 1;
                }

                if curr_block >= 50000 {
                    tooManyBlocks(50000);
                }

                curr_block += 1;
                unsafe { bStart[curr_block as usize] = bits_read };
            }
        }
    }

    bsClose(bs_in);

    if rb_ctr < 1 {
        eprintln!("{}: sorry, I couldn't find any block boundaries.", unsafe { std::ffi::CStr::from_ptr(progName.as_mut_ptr()).to_str().unwrap() });
        std::process::exit(1);
    }

    eprintln!("{}: splitting into blocks", unsafe { std::ffi::CStr::from_ptr(progName.as_mut_ptr()).to_str().unwrap() });

    let filename_cstr = std::ffi::CString::new(filename).unwrap();
    in_file = unsafe { fopen(filename_cstr.as_ptr(), b"rb\0".as_ptr() as *const i8) };
    if in_file.is_null() {
        eprintln!("{}: can't open `{}`", unsafe { std::ffi::CStr::from_ptr(progName.as_mut_ptr()).to_str().unwrap() }, filename);
        std::process::exit(1);
    }

    bs_in = bsOpenReadStream(in_file);

    block_crc = 0;
    bs_wr = std::ptr::null_mut();
    bits_read = 0;
    out_file = std::ptr::null_mut();
    wr_block = 0;

    loop {
        b = unsafe { bsGetBit(bs_in) };
        if b == 2 {
            break;
        }

        buff_hi = buff_hi << 1 | buff_lo >> 31;
        buff_lo = buff_lo << 1 | (b & 1) as u32;

        if bits_read == 47u64.wrapping_add(unsafe { rbStart[wr_block as usize] }) {
            block_crc = buff_hi << 16 | buff_lo >> 16;
        }

        if !out_file.is_null() && bits_read >= unsafe { rbStart[wr_block as usize] } && bits_read <= unsafe { rbEnd[wr_block as usize] } {
            unsafe { bsPutBit(bs_wr, b) };
        }

        bits_read = bits_read.wrapping_add(1);

        if bits_read == unsafe { rbEnd[wr_block as usize].wrapping_add(1) } {
            if !out_file.is_null() {
                unsafe { bsPutUChar(bs_wr, 0x17) };
                unsafe { bsPutUChar(bs_wr, 0x72) };
                unsafe { bsPutUChar(bs_wr, 0x45) };
                unsafe { bsPutUChar(bs_wr, 0x38) };
                unsafe { bsPutUChar(bs_wr, 0x50) };
                unsafe { bsPutUChar(bs_wr, 0x90) };
                unsafe { bsPutUInt32(bs_wr, block_crc) };
                bsClose(bs_wr);
                out_file = std::ptr::null_mut();
            }

            if wr_block >= rb_ctr {
                break;
            }

            wr_block += 1;
        } else if bits_read == unsafe { rbStart[wr_block as usize] } {
            let mut split: *mut i8 = std::ptr::null_mut();
            let mut ofs: i32 = 0;
            let mut k: i32 = 0;

            k = 0;
            while k < 2000 {
                unsafe { outFileName[k as usize] = 0 };
                k += 1;
            }

            unsafe {
                outFileName[..filename.len()].copy_from_slice(&filename.as_bytes().iter().map(|&b| b as i8).collect::<Vec<_>>());
                outFileName[filename.len()] = 0;
            }

            let out_file_name_cstr = std::ffi::CString::new(filename).unwrap();
            split = unsafe { strrchr(outFileName.as_mut_ptr(), '/' as i32) };

            if split.is_null() {
                split = unsafe { outFileName.as_mut_ptr() };
            } else {
                split = unsafe { split.offset(1) };
            }

            ofs = unsafe { split.offset_from(outFileName.as_mut_ptr()) as i32 };

            let mut rec_name = format!("rec{:05}", wr_block + 1);
            let rec_name_bytes = rec_name.as_bytes();
            let split_start = unsafe { split as *mut u8 };
            for (i, &byte) in rec_name_bytes.iter().enumerate() {
                unsafe { *split_start.offset(i as isize) = byte };
            }
            unsafe { *split_start.offset(rec_name_bytes.len() as isize) = 0 };

            p = split;
            while unsafe { *p } != 0 {
                if unsafe { *p } == ' ' as i8 {
                    unsafe { *p = '0' as i8 };
                }
                p = unsafe { p.offset(1) };
            }

            let ofs_filename = &filename[ofs as usize..];
            let mut temp_out_file_name = String::from_utf8_lossy(unsafe { &outFileName.iter().map(|&c| c as u8).collect::<Vec<_>>() }).into_owned();
            temp_out_file_name.truncate(temp_out_file_name.find('\0').unwrap_or(temp_out_file_name.len()));
            let out_file_name_with_ofs = format!("{}{}", temp_out_file_name, ofs_filename);

            let mut out_file_name_with_bz2 = out_file_name_with_ofs.clone();
            if unsafe { endsInBz2(outFileName.as_mut_ptr()) } == 0 {
                out_file_name_with_bz2.push_str(".bz2");
            }

            unsafe { outFileName.iter_mut().for_each(|c| *c = 0) };
            unsafe { outFileName[..out_file_name_with_bz2.len()].copy_from_slice(&out_file_name_with_bz2.as_bytes().iter().map(|&b| b as i8).collect::<Vec<_>>()) };
            unsafe { outFileName[out_file_name_with_bz2.len()] = 0 };

            let out_file_name_cstr = std::ffi::CString::new(out_file_name_with_bz2.clone()).unwrap();
            eprintln!("   writing block {} to `{}` ...", wr_block + 1, out_file_name_with_bz2);

            out_file = unsafe { fopen(out_file_name_cstr.as_ptr(), b"wb\0".as_ptr() as *const i8) };
            if out_file.is_null() {
                eprintln!("{}: can't write `{}`", unsafe { std::ffi::CStr::from_ptr(progName.as_mut_ptr()).to_str().unwrap() }, out_file_name_with_bz2);
                std::process::exit(1);
            }

            bs_wr = bsOpenWriteStream(out_file);
            unsafe { bsPutUChar(bs_wr, 0x42) };
            unsafe { bsPutUChar(bs_wr, 0x5a) };
            unsafe { bsPutUChar(bs_wr, 0x68) };
            unsafe { bsPutUChar(bs_wr, 0x39) };
            unsafe { bsPutUChar(bs_wr, 0x31) };
            unsafe { bsPutUChar(bs_wr, 0x41) };
            unsafe { bsPutUChar(bs_wr, 0x59) };
            unsafe { bsPutUChar(bs_wr, 0x26) };
            unsafe { bsPutUChar(bs_wr, 0x53) };
            unsafe { bsPutUChar(bs_wr, 0x59) };
        }
    }

    eprintln!("{}: finished", unsafe { std::ffi::CStr::from_ptr(progName.as_mut_ptr()).to_str().unwrap() });
    0
}
pub fn main() {
    let args: Vec<String> = std::env::args().collect();
    let c_args: Vec<std::ffi::CString> = args
        .iter()
        .map(|arg| std::ffi::CString::new(arg.clone()).expect("Failed to convert argument into CString."))
        .collect();
    let mut arg_ptrs: Vec<*mut i8> = c_args
        .iter()
        .map(|arg| arg.as_ptr() as *mut i8)
        .collect();
    arg_ptrs.push(std::ptr::null_mut());

    std::process::exit(main_0((arg_ptrs.len() - 1) as i32, arg_ptrs.as_mut_ptr()) as i32);
}
/*-----------------------------------------------------------*/
/*--- end                                  bzip2recover.c ---*/
/*-----------------------------------------------------------*/
