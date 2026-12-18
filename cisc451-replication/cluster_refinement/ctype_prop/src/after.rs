use ::libc;
// #[no_mangle]
// #[inline]
// #[linkage = "external"]
pub fn c_isalnum(c: i32) -> bool {
    match c {
        48..=57 | 65..=90 | 97..=122 => true,
        _ => false,
    }
}
// #[no_mangle]
// #[inline]
// #[linkage = "external"]
pub fn c_isalpha(c: i32) -> bool {
    match c {
        65..=90 | 97..=122 => true,
        _ => false,
    }
}
// #[no_mangle]
// #[inline]
// #[linkage = "external"]
pub fn c_isascii(c: i32) -> bool {
    match c {
        0..=127 => true,
        _ => false,
    }
}
// #[no_mangle]
// #[inline]
// #[linkage = "external"]
pub fn c_isblank(c: libc::c_int) -> bool {
    c == ' ' as i32 || c == '\t' as i32
}
// #[no_mangle]
// #[inline]
// #[linkage = "external"]
pub fn c_iscntrl(c: libc::c_int) -> bool {
    match c {
        7 | 8 | 12 | 10 | 13 | 9 | 11 | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 14 | 15 | 16 | 17
        | 18 | 19 | 20 | 21 | 22 | 23 | 24 | 25 | 26 | 27 | 28 | 29 | 30 | 31 | 127 => {
            return true;
        }
        _ => return false,
    };
}
// #[no_mangle]
// #[inline]
// #[linkage = "external"]
pub fn c_isdigit(c: i32) -> bool {
    match c {
        48..=57 => true,
        _ => false,
    }
}
// #[no_mangle]
// #[inline]
// #[linkage = "external"]
pub fn c_isgraph(c: i32) -> bool {
    match c {
        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100 | 101 | 102
        | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113 | 114 | 115
        | 116 | 117 | 118 | 119 | 120 | 121 | 122 | 33 | 34 | 35 | 36 | 37 | 38 | 39 | 40
        | 41 | 42 | 43 | 44 | 45 | 46 | 47 | 58 | 59 | 60 | 61 | 62 | 63 | 64 | 91 | 92
        | 93 | 94 | 95 | 96 | 123 | 124 | 125 | 126 | 65 | 66 | 67 | 68 | 69 | 70 | 71
        | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84 | 85 | 86 | 87
        | 88 | 89 | 90 => true,
        _ => false,
    }
}
// #[no_mangle]
// #[inline]
// #[linkage = "external"]
pub fn c_islower(c: i32) -> bool {
    match c {
        97 | 98 | 99 | 100 | 101 | 102 | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110
        | 111 | 112 | 113 | 114 | 115 | 116 | 117 | 118 | 119 | 120 | 121 | 122 => true,
        _ => false,
    }
}
// #[no_mangle]
// #[inline]
// #[linkage = "external"]
pub fn c_isprint(c: i32) -> bool {
    match c {
        32 | 48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100 | 101
        | 102 | 103 | 104 | 105 | 106 | 107 | 108 | 109 | 110 | 111 | 112 | 113 | 114
        | 115 | 116 | 117 | 118 | 119 | 120 | 121 | 122 | 33 | 34 | 35 | 36 | 37 | 38
        | 39 | 40 | 41 | 42 | 43 | 44 | 45 | 46 | 47 | 58 | 59 | 60 | 61 | 62 | 63 | 64
        | 91 | 92 | 93 | 94 | 95 | 96 | 123 | 124 | 125 | 126 | 65 | 66 | 67 | 68 | 69
        | 70 | 71 | 72 | 73 | 74 | 75 | 76 | 77 | 78 | 79 | 80 | 81 | 82 | 83 | 84 | 85
        | 86 | 87 | 88 | 89 | 90 => true,
        _ => false,
    }
}
// #[no_mangle]
// #[inline]
// #[linkage = "external"]
pub fn c_ispunct(c: i32) -> bool {
    match c {
        33 | 34 | 35 | 36 | 37 | 38 | 39 | 40 | 41 | 42 | 43 | 44 | 45 | 46 | 47 | 58
        | 59 | 60 | 61 | 62 | 63 | 64 | 91 | 92 | 93 | 94 | 95 | 96 | 123 | 124 | 125
        | 126 => true,
        _ => false,
    }
}
// #[no_mangle]
// #[inline]
// #[linkage = "external"]
pub fn c_isspace(c: i32) -> bool {
    match c {
        32 | 9 | 10 | 11 | 12 | 13 => true,
        _ => false,
    }
}
// #[no_mangle]
// #[inline]
// #[linkage = "external"]
pub fn c_isupper(c: i32) -> bool {
    match c {
        65..=90 => true,
        _ => false,
    }
}
// #[no_mangle]
// #[inline]
// #[linkage = "external"]
pub unsafe extern "C" fn c_isxdigit(mut c: libc::c_int) -> bool {
    match c {
        48 | 49 | 50 | 51 | 52 | 53 | 54 | 55 | 56 | 57 | 97 | 98 | 99 | 100 | 101 | 102
        | 65 | 66 | 67 | 68 | 69 | 70 => return 1 as libc::c_int != 0,
        _ => return 0 as libc::c_int != 0,
    };
}
// #[no_mangle]
// #[inline]
// #[linkage = "external"]
pub fn c_tolower(c: i32) -> i32 {
    match c {
        65..=90 => c - 'A' as i32 + 'a' as i32,
        _ => c,
    }
}
// #[no_mangle]
// #[inline]
// #[linkage = "external"]
pub fn c_toupper(c: i32) -> i32 {
    match c {
        97..=122 => c - 'a' as i32 + 'A' as i32,
        _ => c,
    }
}


pub fn set_binary_mode(fd: i32, mode: i32) -> i32 {
    __gl_setmode(fd, mode)
}

pub fn __gl_setmode(_fd: i32, _mode: i32) -> i32 {
    0
}


extern "C" {
    fn rpl_fclose(stream: *mut FILE) -> libc::c_int;
    fn ferror_unlocked(__stream: *mut FILE) -> libc::c_int;
    fn __errno_location() -> *mut libc::c_int;
    fn __fpending(__fp: *mut FILE) -> size_t;
}
pub type size_t = libc::c_ulong;
pub type __off_t = libc::c_long;
pub type __off64_t = libc::c_long;


use libc::FILE;
fn close_stream(stream: *mut FILE) -> i32 {
    let some_pending: bool = unsafe { __fpending(stream) != 0 };
    let prev_fail: bool = unsafe { ferror_unlocked(stream) != 0 };
    let fclose_fail: bool = unsafe { rpl_fclose(stream) != 0 };
    if prev_fail
        || fclose_fail
            && (some_pending || unsafe { *__errno_location() != 9 })
    {
        if !fclose_fail {
            unsafe { *__errno_location() = 0 };
        }
        return -1;
    }
    0
}
