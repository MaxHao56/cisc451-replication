unsafe extern "C" fn ateol(mut lil: lil_t) -> std::os::raw::c_int {
    return ((*lil).ignoreeol == 0 &&
                (*(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int ==
                     '\n' as i32 ||
                     *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int
                         == '\r' as i32 ||
                     *(*lil).code.offset((*lil).head as isize) as std::os::raw::c_int
                         == ';' as i32)) as std::os::raw::c_int;
}