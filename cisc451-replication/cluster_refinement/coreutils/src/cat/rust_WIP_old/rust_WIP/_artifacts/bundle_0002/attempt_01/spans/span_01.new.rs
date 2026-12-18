pub fn quotearg_free() {
    unsafe {
        let mut sv: *mut slotvec = slotvec;
        let mut i: libc::c_int = 1;
        while i < nslots {
            free((*sv.offset(i as isize)).val as *mut libc::c_void);
            i += 1;
        }
        if (*sv.offset(0 as libc::c_int as isize)).val != slot0.as_mut_ptr() {
            free((*sv.offset(0 as libc::c_int as isize)).val as *mut libc::c_void);
            slotvec0.size = ::core::mem::size_of::<[libc::c_char; 256]>() as libc::c_ulong;
            slotvec0.val = slot0.as_mut_ptr();
        }
        if sv != &mut slotvec0 as *mut slotvec {
            free(sv as *mut libc::c_void);
            slotvec = &mut slotvec0;
        }
        nslots = 1;
    }
}