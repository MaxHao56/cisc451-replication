unsafe extern "C" fn writers_are_dead() -> bool {
    if nbpids == 0 {
        return false;
    }
    for i in 0..nbpids {
        if kill(*pids.offset(i as isize), 0) == 0 || *__errno_location() == 1 {
            return false;
        }
    }
    true
}
unsafe extern "C" fn tail_forever(
    mut f: *mut File_spec,
    mut n_files: size_t,
    mut sleep_interval: libc::c_double,
)