pub unsafe extern "C" fn mcel_scan(
    p: *const libc::c_char,
    lim: *const libc::c_char,
) -> mcel_t {
    let c = *p;
    if mcel_isbasic(c) {
        return mcel_ch(c as char32_t, 1);
    }

    let mut mbs: mbstate_t = mbstate_t {
        __count: 0,
        __value: C2RustUnnamed { __wch: 0 },
    };
    mbs.__count = 0;

    let mut ch: char32_t = 0;
    let len = mbrtoc32(
        &mut ch,
        p,
        lim.offset_from(p) as libc::c_long as size_t,
        &mut mbs,
    );

    if usize::MAX / 2 < len.try_into().unwrap() {
        return mcel_err(c as libc::c_uchar);
    }

