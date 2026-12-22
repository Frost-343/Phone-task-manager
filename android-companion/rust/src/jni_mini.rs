//! Minimal zero-dependency JNI helpers for Android `cdylib` modules.
//! Function table offsets follow the standard JNI `JNINativeInterface` layout.

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};

pub type JBoolean = u8;
pub type JInt = i32;
pub type JLong = i64;
pub type JFloat = f32;
pub type JObject = *mut c_void;
pub type JClass = JObject;
pub type JString = JObject;
pub type JNIEnv = *mut *const *const c_void;

const IDX_NEW_STRING_UTF: usize = 167;
const IDX_GET_STRING_UTF_CHARS: usize = 169;
const IDX_RELEASE_STRING_UTF_CHARS: usize = 170;

type FnNewStringUtf = unsafe extern "C" fn(JNIEnv, *const c_char) -> JString;
type FnGetStringUtfChars = unsafe extern "C" fn(JNIEnv, JString, *mut JBoolean) -> *const c_char;
type FnReleaseStringUtfChars = unsafe extern "C" fn(JNIEnv, JString, *const c_char);

/// Converts a Rust string slice into a Java `String` (`jstring`).
pub fn new_jstring(env: JNIEnv, text: &str) -> JString {
    if env.is_null() {
        return std::ptr::null_mut();
    }
    let Ok(c_str) = CString::new(text.replace('\0', "")) else {
        return std::ptr::null_mut();
    };
    unsafe {
        let vtable = *env;
        let func: FnNewStringUtf = std::mem::transmute(*vtable.add(IDX_NEW_STRING_UTF));
        func(env, c_str.as_ptr())
    }
}

/// Reads a Java `String` (`jstring`) into an owned Rust `String`.
pub fn get_rust_string(env: JNIEnv, jstr: JString) -> String {
    if env.is_null() || jstr.is_null() {
        return String::new();
    }
    unsafe {
        let vtable = *env;
        let get_chars: FnGetStringUtfChars =
            std::mem::transmute(*vtable.add(IDX_GET_STRING_UTF_CHARS));
        let release_chars: FnReleaseStringUtfChars =
            std::mem::transmute(*vtable.add(IDX_RELEASE_STRING_UTF_CHARS));

        let ptr = get_chars(env, jstr, std::ptr::null_mut());
        if ptr.is_null() {
            return String::new();
        }
        let result = CStr::from_ptr(ptr).to_string_lossy().into_owned();
        release_chars(env, jstr, ptr);
        result
    }
}
