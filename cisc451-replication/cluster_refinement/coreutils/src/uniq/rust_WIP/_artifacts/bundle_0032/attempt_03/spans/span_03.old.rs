pub unsafe extern "C" fn __xargmatch_internal(
    mut context: *const libc::c_char,
    mut arg: *const libc::c_char,
    mut arglist: *const *const libc::c_char,
    mut vallist: *const libc::c_void,
    mut valsize: size_t,
    mut exit_fn: argmatch_exit_fn,
    mut allow_abbreviation: bool,
) -> ptrdiff_t {
    let mut res: ptrdiff_t = 0;
    if allow_abbreviation {
        res = argmatch(arg, arglist, vallist, valsize);
    } else {
        res = argmatch_exact(arg, arglist);
    }
    if res >= 0 as libc::c_int as libc::c_long {
        return res;
    }
    argmatch_invalid(context, arg, res);
    argmatch_valid(arglist, vallist, valsize);
    (Some(exit_fn.expect("non-null function pointer")))
        .expect("non-null function pointer")();
    return -(1 as libc::c_int) as ptrdiff_t;
}