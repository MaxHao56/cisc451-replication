unsafe extern "C" fn substitute(mut lil: lil_t) -> lil_list_t {
    let mut words: lil_list_t = lil_alloc_list();
    skip_spaces(lil);
    while (*lil).head < (*lil).clen && ateol(lil) == 0 && (*lil).error == 0 {
        let mut w: lil_value_t = alloc_value(0 as *const std::os::raw::c_char);
        loop  {
            let mut head: size_t = (*lil).head;
            let mut wp: lil_value_t = next_word(lil);
            if head == (*lil).head {
                /* something wrong, the parser can't proceed */
                lil_free_value(w);
                lil_free_value(wp);
                lil_free_list(words);
                return 0 as lil_list_t
            }
            lil_append_val(w, wp);
            lil_free_value(wp);
            if !((*lil).head < (*lil).clen && ateol(lil) == 0 &&
                     isspace(*(*lil).code.offset((*lil).head as isize) as
                                 std::os::raw::c_int) == 0 && (*lil).error == 0) {
                break ;
            }
        }
        skip_spaces(lil);
        lil_list_append(words, w);
    }
    return words;
}