use super::{Result, Vst3Error, check};
use ::vst3::{Class, ComWrapper, Steinberg::*};
use std::{
    ffi::c_void,
    io::{Cursor, Write},
    sync::Mutex,
};

#[derive(Default)]
struct Stream(Mutex<Cursor<Vec<u8>>>);
impl Class for Stream {
    type Interfaces = (IBStream,);
}
impl IBStreamTrait for Stream {
    unsafe fn read(&self, buf: *mut c_void, n: i32, count: *mut i32) -> tresult {
        if n < 0 || (buf.is_null() && n != 0) {
            return kInvalidArgument;
        }
        let mut cursor = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let len = if n == 0 {
            0
        } else {
            // The caller provides writable storage, which may be uninitialized.
            let start = cursor.position() as usize;
            let bytes = cursor.get_ref().get(start..).unwrap_or_default();
            let len = bytes.len().min(n as usize);
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), buf.cast(), len) };
            cursor.set_position((start + len) as u64);
            len as i32
        };
        if !count.is_null() {
            unsafe { count.write(len) }
        }
        // Match Steinberg MemoryStream::read: return kResultOk on short reads/EOF and report actual count.
        kResultOk
    }
    unsafe fn write(&self, buf: *mut c_void, n: i32, count: *mut i32) -> tresult {
        if n < 0 || (buf.is_null() && n != 0) {
            return kInvalidArgument;
        }
        let mut cursor = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if cursor.position() + n as u64 > i32::MAX as u64 {
            return kInvalidArgument;
        }
        if n > 0
            && cursor
                .write_all(unsafe { std::slice::from_raw_parts(buf.cast(), n as usize) })
                .is_err()
        {
            return kResultFalse;
        }
        if !count.is_null() {
            unsafe { count.write(n) }
        }
        kResultOk
    }
    unsafe fn seek(&self, pos: i64, mode: i32, out: *mut i64) -> tresult {
        let mut cursor = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let base = match mode {
            0 => 0,
            1 => cursor.position() as i64,
            2 => cursor.get_ref().len() as i64,
            _ => return kInvalidArgument,
        };
        let Some(next) = base
            .checked_add(pos)
            .filter(|p| (0..=i32::MAX as i64).contains(p))
        else {
            return kInvalidArgument;
        };
        cursor.set_position(next as u64);
        if !out.is_null() {
            unsafe { out.write(next) }
        }
        kResultOk
    }
    unsafe fn tell(&self, out: *mut i64) -> tresult {
        if out.is_null() {
            return kInvalidArgument;
        }
        unsafe { self.seek(0, 1, out) }
    }
}

pub(super) fn capture(call: impl FnOnce(*mut IBStream) -> i32) -> Result<Option<Vec<u8>>> {
    let stream = ComWrapper::new(Stream::default());
    let ptr = stream.as_com_ref::<IBStream>().ok_or(Vst3Error::Missing)?;
    let code = call(ptr.as_ptr());
    if code == kNotImplemented || code == kResultFalse {
        return Ok(None);
    }
    check(code, "getState")?;
    let mut cursor = stream.0.lock().map_err(|_| Vst3Error::Call("stream"))?;
    Ok(Some(std::mem::take(cursor.get_mut())))
}
pub(super) fn restore(
    data: &[u8],
    operation: &'static str,
    call: impl FnOnce(*mut IBStream) -> i32,
) -> Result<()> {
    restore_inner(data, operation, false, call)
}
pub(super) fn restore_optional(
    data: &[u8],
    operation: &'static str,
    call: impl FnOnce(*mut IBStream) -> i32,
) -> Result<()> {
    restore_inner(data, operation, true, call)
}
fn restore_inner(
    data: &[u8],
    operation: &'static str,
    allow_not_implemented: bool,
    call: impl FnOnce(*mut IBStream) -> i32,
) -> Result<()> {
    let stream = ComWrapper::new(Stream(Mutex::new(Cursor::new(data.to_vec()))));
    let ptr = stream.as_com_ref::<IBStream>().ok_or(Vst3Error::Missing)?;
    let code = call(ptr.as_ptr());
    if allow_not_implemented && code == kNotImplemented {
        return Ok(());
    }
    check(code, operation)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stream_seek_overwrite_and_short_read() {
        let stream = Stream::default();
        let mut input = [0u8, 255, 42];
        let mut output = [0u8; 4];
        let mut count = 0;
        let mut pos = 0;
        unsafe {
            assert_eq!(
                stream.write(input.as_mut_ptr().cast(), 3, &mut count),
                kResultOk
            );
            assert_eq!(count, 3);
            assert_eq!(stream.seek(-1, 2, &mut pos), kResultOk);
            assert_eq!(pos, 2);
            assert_eq!(
                stream.write(input.as_mut_ptr().cast(), 1, &mut count),
                kResultOk
            );
            assert_eq!(stream.seek(-4, 1, &mut pos), kInvalidArgument);
            assert_eq!(stream.seek(0, 0, &mut pos), kResultOk);
            assert_eq!(
                stream.read(output.as_mut_ptr().cast(), 4, &mut count),
                kResultOk
            );
            assert_eq!(count, 3);
            assert_eq!(output, [0, 255, 0, 0]);
            assert_eq!(
                stream.read(output.as_mut_ptr().cast(), 4, &mut count),
                kResultOk
            );
            assert_eq!(count, 0);
        }
    }
    #[test]
    fn restore_optional_allows_only_not_implemented() {
        assert!(restore_optional(&[1, 2], "setComponentState", |_| kResultOk).is_ok());
        assert!(restore_optional(&[1, 2], "setComponentState", |_| kNotImplemented).is_ok());
        assert!(matches!(
            restore_optional(&[1, 2], "setComponentState", |_| kResultFalse),
            Err(Vst3Error::Status {
                operation: "setComponentState",
                code,
            }) if code == kResultFalse
        ));
        assert!(matches!(
            restore(&[1, 2], "component setState", |_| kNotImplemented),
            Err(Vst3Error::Status {
                operation: "component setState",
                code,
            }) if code == kNotImplemented
        ));
    }
}
