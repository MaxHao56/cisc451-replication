unsafe extern "C" fn applySavedTimeInfoToOutputFile(mut dstName: *mut Char) {
    let mut retVal: IntNative = 0;
    let mut uTimBuf: utimbuf = utimbuf{actime: 0, modtime: 0,};
    uTimBuf.actime = fileMetaInfo.st_atimespec.tv_sec;
    uTimBuf.modtime = fileMetaInfo.st_mtimespec.tv_sec;
    retVal = utime(dstName, &mut uTimBuf);
    if retVal != 0 as std::os::raw::c_int { ioError(); };
}