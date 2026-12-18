unsafe extern "C" fn dot_or_dotdot(file_name: *const libc::c_char) -> bool {
    if *file_name.offset(0) as libc::c_int == '.' as i32 {
        let sep = *file_name.offset(if (*file_name.offset(1) as libc::c_int == '.' as i32) as i32 + 1) as libc::c_char;
        return sep == 0 || sep as libc::c_int == '/' as i32;
    } else {
        return false;
    }
}
#[inline]
unsafe extern "C" fn psame_inode(mut a: *const stat, mut b: *const stat) -> bool {
    return (*a).st_dev ^ (*b).st_dev | (*a).st_ino ^ (*b).st_ino == 0;
}