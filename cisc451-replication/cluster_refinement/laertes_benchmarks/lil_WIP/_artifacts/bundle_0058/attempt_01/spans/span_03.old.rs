unsafe extern "C" fn fnc_upeval(mut lil: lil_t, mut argc: size_t,
                                mut argv: *mut lil_value_t) -> lil_value_t {
    let mut thisenv: lil_env_t = (*lil).env;
    let mut thisdownenv: lil_env_t = (*lil).downenv;
    let mut r: lil_value_t = 0 as *mut _lil_value_t;
    if (*lil).rootenv == thisenv { return fnc_eval(lil, argc, argv) }
    (*lil).env = (*thisenv).parent;
    (*lil).downenv = thisenv;
    r = fnc_eval(lil, argc, argv);
    (*lil).env = thisenv;
    (*lil).downenv = thisdownenv;
    return r;
}