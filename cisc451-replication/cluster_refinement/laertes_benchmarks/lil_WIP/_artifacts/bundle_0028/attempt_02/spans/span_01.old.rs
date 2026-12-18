pub unsafe extern "C" fn lil_list_get(mut list: lil_list_t, mut index: size_t)
 -> lil_value_t {
    return if index >= (*list).c {
               0 as lil_value_t
           } else { *(*list).v.offset(index as isize) };
}