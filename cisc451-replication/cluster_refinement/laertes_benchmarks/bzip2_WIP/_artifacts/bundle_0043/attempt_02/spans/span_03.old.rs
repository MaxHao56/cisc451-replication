unsafe extern "C" fn saveInputFileMetaInfo(mut srcName: *mut Char) {
    let mut retVal: IntNative = 0;
    /* Note use of stat here, not lstat. */
    retVal = stat(srcName, &mut fileMetaInfo);
    if retVal != 0 as std::os::raw::c_int { ioError(); };
}