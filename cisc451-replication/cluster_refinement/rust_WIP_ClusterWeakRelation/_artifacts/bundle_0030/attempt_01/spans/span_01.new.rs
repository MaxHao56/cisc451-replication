            return _gl_alloc_nomem();
        }
        n = 0;
    }
    if (u64::MAX) < s as u64 {
        if n != 0 {
            return _gl_alloc_nomem();
        }
        s = 0;
    }
    return calloc(n as libc::c_ulong, s as libc::c_ulong);
}
#[no_mangle]
#[inline]
#