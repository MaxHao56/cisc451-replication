unsafe extern "C" fn register_stdcmds(mut lil: lil_t) {
    lil_register(lil, b"reflect\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_reflect as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"func\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_func as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"rename\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_rename as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"unusedname\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_unusedname as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"quote\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_quote as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"set\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_set as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"local\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_local as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"write\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_write as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"print\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_print as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"eval\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_eval as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"topeval\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_topeval as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"upeval\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_upeval as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"downeval\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_downeval as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"enveval\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_enveval as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"jaileval\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_jaileval as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"count\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_count as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"index\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_index as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"indexof\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_indexof as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"filter\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_filter as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"list\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_list as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"append\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_append as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"slice\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_slice as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"subst\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_subst as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"concat\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_concat as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"foreach\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_foreach as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"return\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_return as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"result\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_result as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"expr\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_expr as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"inc\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_inc as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"dec\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_dec as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"read\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_read as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"store\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_store as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"if\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_if as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"while\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_while as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"for\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_for as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"char\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_char as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"charat\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_charat as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"codeat\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_codeat as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"substr\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_substr as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"strpos\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_strpos as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"length\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_length as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"trim\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_trim as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"ltrim\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_ltrim as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"rtrim\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_rtrim as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"strcmp\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_strcmp as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"streq\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_streq as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"repstr\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_repstr as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"split\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_split as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"try\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_try as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"error\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_error as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"exit\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_exit as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"source\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_source as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"lmap\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_lmap as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"rand\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_rand as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"catcher\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_catcher as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    lil_register(lil, b"watch\x00" as *const u8 as *const std::os::raw::c_char,
                 Some(fnc_watch as
                          unsafe extern "C" fn(_: lil_t, _: size_t,
                                               _: *mut lil_value_t)
                              -> lil_value_t));
    (*lil).syscmds = (*lil).cmds;
}