use ::vst3::{
    Class, ComWrapper,
    Steinberg::{Vst::*, *},
};
use std::{
    ffi::{CStr, CString, c_void},
    ptr,
    sync::Mutex,
};

impl Default for Message {
    fn default() -> Self {
        Self {
            ids: Mutex::default(),
            attributes: ComWrapper::new(Attributes::default()),
        }
    }
}
pub(super) struct Message {
    ids: Mutex<Vec<CString>>,
    attributes: ComWrapper<Attributes>,
}
impl Class for Message {
    type Interfaces = (IMessage,);
}
impl IMessageTrait for Message {
    unsafe fn getMessageID(&self) -> FIDString {
        self.ids
            .lock()
            .ok()
            .and_then(|ids| ids.last().map(|id| id.as_ptr()))
            .unwrap_or(ptr::null())
    }
    unsafe fn setMessageID(&self, id: FIDString) {
        if !id.is_null()
            && let Ok(mut ids) = self.ids.lock()
        {
            ids.push(unsafe { CStr::from_ptr(id) }.to_owned());
        }
    }
    unsafe fn getAttributes(&self) -> *mut IAttributeList {
        self.attributes
            .as_com_ref::<IAttributeList>()
            .map_or(ptr::null_mut(), |a| a.as_ptr())
    }
}
enum Value {
    Integer(i64),
    Float(f64),
    Text(Vec<TChar>),
    Binary(Vec<u8>),
}
// IMessage is a control-thread service. Keep previous allocations alive because
// getBinary returns borrowed storage which must survive the call.
#[derive(Default)]
pub(super) struct Attributes(Mutex<Vec<(CString, Value)>>);
impl Class for Attributes {
    type Interfaces = (IAttributeList,);
}
impl Attributes {
    unsafe fn set(&self, id: FIDString, value: Value) -> tresult {
        if id.is_null() {
            return kInvalidArgument;
        }
        let Ok(mut entries) = self.0.lock() else {
            return kResultFalse;
        };
        entries.push((unsafe { CStr::from_ptr(id) }.to_owned(), value));
        kResultOk
    }
    unsafe fn get(&self, id: FIDString, read: impl FnOnce(&Value) -> tresult) -> tresult {
        if id.is_null() {
            return kInvalidArgument;
        }
        let key = unsafe { CStr::from_ptr(id) };
        let Ok(entries) = self.0.lock() else {
            return kResultFalse;
        };
        entries
            .iter()
            .rev()
            .find(|(k, _)| k.as_c_str() == key)
            .map_or(kResultFalse, |(_, v)| read(v))
    }
}
impl IAttributeListTrait for Attributes {
    unsafe fn setInt(&self, id: FIDString, v: i64) -> tresult {
        unsafe { self.set(id, Value::Integer(v)) }
    }
    unsafe fn getInt(&self, id: FIDString, out: *mut i64) -> tresult {
        if out.is_null() {
            return kInvalidArgument;
        }
        unsafe {
            self.get(id, |v| {
                let Value::Integer(x) = v else {
                    return kResultFalse;
                };
                out.write(*x);
                kResultOk
            })
        }
    }
    unsafe fn setFloat(&self, id: FIDString, v: f64) -> tresult {
        unsafe { self.set(id, Value::Float(v)) }
    }
    unsafe fn getFloat(&self, id: FIDString, out: *mut f64) -> tresult {
        if out.is_null() {
            return kInvalidArgument;
        }
        unsafe {
            self.get(id, |v| {
                let Value::Float(x) = v else {
                    return kResultFalse;
                };
                out.write(*x);
                kResultOk
            })
        }
    }
    unsafe fn setString(&self, id: FIDString, s: *const TChar) -> tresult {
        if s.is_null() {
            return kInvalidArgument;
        }
        unsafe {
            let mut n = 0;
            while *s.add(n) != 0 {
                n += 1
            }
            self.set(id, Value::Text(std::slice::from_raw_parts(s, n).to_vec()))
        }
    }
    unsafe fn getString(&self, id: FIDString, s: *mut TChar, bytes: u32) -> tresult {
        let cap = bytes as usize / size_of::<TChar>();
        if s.is_null() || cap == 0 {
            return kInvalidArgument;
        }
        unsafe {
            self.get(id, |v| {
                let Value::Text(x) = v else {
                    return kResultFalse;
                };
                let n = x.len().min(cap - 1);
                ptr::copy_nonoverlapping(x.as_ptr(), s, n);
                s.add(n).write(0);
                kResultOk
            })
        }
    }
    unsafe fn setBinary(&self, id: FIDString, data: *const c_void, n: u32) -> tresult {
        if data.is_null() {
            return kInvalidArgument;
        }
        unsafe {
            self.set(
                id,
                Value::Binary(std::slice::from_raw_parts(data.cast(), n as usize).to_vec()),
            )
        }
    }
    unsafe fn getBinary(&self, id: FIDString, data: *mut *const c_void, n: *mut u32) -> tresult {
        if data.is_null() || n.is_null() {
            return kInvalidArgument;
        }
        unsafe {
            self.get(id, |v| {
                let Value::Binary(x) = v else {
                    return kResultFalse;
                };
                data.write(x.as_ptr().cast());
                n.write(x.len() as u32);
                kResultOk
            })
        }
    }
}
