extern "C" fn islilspecial(mut ch: std::os::raw::c_char) -> std::os::raw::c_int {
    return (ch as std::os::raw::c_int == '$' as i32 || ch as std::os::raw::c_int == '{' as i32
                || ch as std::os::raw::c_int == '}' as i32 ||
                ch as std::os::raw::c_int == '[' as i32 ||
                ch as std::os::raw::c_int == ']' as i32 ||
                ch as std::os::raw::c_int == '\"' as i32 ||
                ch as std::os::raw::c_int == '\'' as i32 ||
                ch as std::os::raw::c_int == ';' as i32) as std::os::raw::c_int;
}