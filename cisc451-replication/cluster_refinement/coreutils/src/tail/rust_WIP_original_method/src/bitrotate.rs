









use ::libc;
pub type __uint8_t = libc::c_uchar;
pub type __uint16_t = libc::c_ushort;
pub type __uint32_t = libc::c_uint;
pub type __uint64_t = libc::c_ulong;
pub type uint8_t = __uint8_t;
pub type uint16_t = __uint16_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type size_t = libc::c_ulong;
#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn rotr8(x: u8, n: i32) -> u8 {
    let n = n as u32 % 8;
    x.rotate_right(n)
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn rotl8(x: u8, n: i32) -> u8 {
    x.rotate_left(n as u32)
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn rotr16(x: u16, n: i32) -> u16 {
    let n = n as u32 % 16;
    x.rotate_right(n)
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn rotl16(x: u16, n: i32) -> u16 {
    let n = n as u32 % 16;
    x.rotate_left(n)
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn rotr_sz(x: usize, n: i32) -> usize {
    x.rotate_right(n as u32)
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn rotl_sz(x: usize, n: i32) -> usize {
    let n = n as usize % (usize::BITS as usize);
    x.rotate_left(n as u32)
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn rotr32(x: u32, n: i32) -> u32 {
    x.rotate_right(n as u32)
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn rotl32(x: u32, n: i32) -> u32 {
    x.rotate_left(n as u32)
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn rotr64(x: u64, n: i32) -> u64 {
    x.rotate_right(n as u32)
}

#[no_mangle]
#[inline]
#[linkage = "external"]
pub fn rotl64(x: u64, n: i32) -> u64 {
    x.rotate_left(n as u32)
}

