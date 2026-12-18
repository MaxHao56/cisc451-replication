unsafe extern "C" fn ee_invalidpunct(mut ch: std::os::raw::c_int) -> std::os::raw::c_int {
    return (ispunct(ch) != 0 && ch != '!' as i32 && ch != '~' as i32 &&
                ch != '(' as i32 && ch != ')' as i32 && ch != '-' as i32 &&
                ch != '+' as i32) as std::os::raw::c_int;
}