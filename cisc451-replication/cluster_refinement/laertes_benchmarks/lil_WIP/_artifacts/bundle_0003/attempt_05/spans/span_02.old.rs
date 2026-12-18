pub unsafe extern "C" fn lil_pop_env(mut lil: lil_t) {
    if !(*(*lil).env).parent.is_null() {
        let mut next: lil_env_t = (*(*lil).env).parent;
        lil_free_env((*lil).env);
        (*lil).env = next
    };
}