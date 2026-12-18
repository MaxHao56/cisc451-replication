            return end;
        }
        cur = 0;
    }
    if end == off_t::MAX || cur < end
        && {
            let (fresh4, fresh5) = size.overflowing_add(end - cur);
            *(&mut size as *mut off_t) = fresh4;
            fresh5 as libc::c_int != 0
        }
    {
        *__errno_location() = 75;
        return -1;
    }
    if cur < end {
        let mut r: off_t = lseek(fd, cur, 0);
        if r < 0 {
            return r;
        }
    }
    return size;
}
unsafe extern "C" fn next_file_name() {
    static mut sufindex: *mut idx_t = 0 as *const idx_t as *mut idx_t;
    static mut outbase_length: idx_t = 0;
    static mut outfile_length: idx_t = 0;
    static mut addsuf_length: idx_t = 0;
    let mut overflow: bool = false;
    let mut widen: bool = false;
    let mut current_block_37: u64;
    if outfile.is_null() {
        overflow = false;
        widen = false;
        current_block_37 = 9769017674192345533;
    } else {
        let mut i_0: idx_t = suffix_length;
        loop {
            let fresh13 = i_0;
            i_0 = i_0 - 1;
            if !(fresh13 != 0 as libc::c_int as libc::c_long) {
                current_block_37 = 14434620278749266018;
                break;
            }
            let ref mut fresh14 = *sufindex.offset(i_0 as isize);
            *fresh14 += 1;
            let _ = *fresh14;
            if suffix_auto as libc::c_int != 0 && i_0 == 0 as libc::c_int as libc::c_long
                && *suffix_alphabet
                    .offset(
                        (*sufindex.offset(0 as libc::c_int as isize)
                            + 1 as libc::c_int as libc::c_long) as isize,
                    ) == 0
            {
                current_block_37 = 9769017674192345533;
                break;
            }
            *outfile_mid
                .offset(
                    i_0 as isize,
                ) = *suffix_alphabet.offset(*sufindex.offset(i_0 as isize) as isize);
            if *outfile_mid.offset(i_0 as isize) != 0 {
                return;
            }
            *sufindex.offset(i_0 as isize) = 0 as libc::c_int as idx_t;
            *outfile_mid
                .offset(
                    i_0 as isize,
                ) = *suffix_alphabet.offset(*sufindex.offset(i_0 as isize) as isize);
        }
        match current_block_37 {
 