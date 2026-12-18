pub unsafe extern "C" fn __xargmatch_internal(
    context: *const libc::c_char,
    arg: *const libc::c_char,
    arglist: *const *const libc::c_char,
    vallist: *const libc::c_void,
    valsize: size_t,
    exit_fn: argmatch_exit_fn,
    allow_abbreviation: bool,
) -> ptrdiff_t {
    let mut res: ptrdiff_t = 0;
    if allow_abbreviation {
        res = argmatch(arg, arglist, vallist, valsize);
    } else {
        res = argmatch_exact(arg, arglist);
    }
    if res >= 0 {
        return res;
    }
    argmatch_invalid(context, arg, res);
    argmatch_valid(arglist, vallist, valsize);
    exit_fn.expect("non-null function pointer")();
    return -1;
}
#