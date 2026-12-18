unsafe extern "C" fn writers_are_dead() -> bool {
    if nbpids == 0 {
        return 0 as libc::c_int != 0;
    }
    let mut i: libc::c_int = 0 as libc::c_int;
    while i < nbpids {
        if kill(*pids.offset(i as isize), 0 as libc::c_int) == 0 as libc::c_int
            || *__errno_location() == 1 as libc::c_int
        {
            return 0 as libc::c_int != 0;
        }
        i += 1;
        i;
    }
    return 1 as libc::c_int != 0;
}