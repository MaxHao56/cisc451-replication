unsafe extern "C" fn psame_inode(mut a: *const stat, mut b: *const stat) -> bool {
    ((*a).st_dev ^ (*b).st_dev) | ((*a).st_ino ^ (*b).st_ino) == 0
}