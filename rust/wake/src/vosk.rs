//! Only the public Vosk C API. The library outlives the model, which outlives
//! each decoder. Nothing in this module runs on the HTTP worker.
use anyhow::{Result, ensure};
use libloading::Library;
use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    path::Path,
    ptr::NonNull,
};

type Handle = *mut c_void;
type Free = unsafe extern "C" fn(Handle);
type Report = unsafe extern "C" fn(Handle) -> *const c_char;

pub struct Model {
    handle: NonNull<c_void>,
    close: Free,
    create: unsafe extern "C" fn(Handle, f32) -> Handle,
    destroy: Free,
    reset: Free,
    decode: unsafe extern "C" fn(Handle, *const c_char, c_int) -> c_int,
    result: Report,
    finish: Report,
    _library: Library,
}
impl Model {
    pub fn load(so: &Path, root: &Path) -> Result<Self> {
        let path = CString::new(root.as_os_str().as_encoded_bytes())?;
        // SAFETY: the administrator supplies an absolute path to libvosk.
        // Resolve every symbol before allocating the native object.
        ensure!(so.is_absolute(), "VOSK_LIBRARY requires an absolute path");
        unsafe {
            let lib = Library::new(so)?;
            let level = lib.get::<unsafe extern "C" fn(c_int)>(b"vosk_set_log_level")?;
            let open =
                lib.get::<unsafe extern "C" fn(*const c_char) -> Handle>(b"vosk_model_new")?;
            level(-1);
            Ok(Self {
                close: *lib.get(b"vosk_model_free")?,
                create: *lib.get(b"vosk_recognizer_new")?,
                destroy: *lib.get(b"vosk_recognizer_free")?,
                decode: *lib.get(b"vosk_recognizer_accept_waveform")?,
                result: *lib.get(b"vosk_recognizer_result")?,
                finish: *lib.get(b"vosk_recognizer_final_result")?,
                reset: *lib.get(b"vosk_recognizer_reset")?,
                handle: NonNull::new(open(path.as_ptr()))
                    .ok_or_else(|| anyhow::anyhow!("Cannot open Vosk model"))?,
                _library: lib,
            })
        }
    }

    pub fn decoder(&self) -> Result<Decoder<'_>> {
        let handle = unsafe { (self.create)(self.handle.as_ptr(), 16000.0) };
        Ok(Decoder {
            model: self,
            handle: NonNull::new(handle)
                .ok_or_else(|| anyhow::anyhow!("Vosk decoder unavailable"))?,
        })
    }
}
impl Drop for Model {
    fn drop(&mut self) {
        unsafe { (self.close)(self.handle.as_ptr()) }
    }
}

pub struct Decoder<'a> {
    model: &'a Model,
    handle: NonNull<c_void>,
}
impl Decoder<'_> {
    fn report(&mut self, report: Report) -> Result<String> {
        // The C string is owned by Vosk until the next recognizer call.
        let value = unsafe { report(self.handle.as_ptr()) };
        ensure!(!value.is_null(), "empty Vosk result");
        Ok(unsafe { CStr::from_ptr(value) }.to_str()?.to_owned())
    }

    pub fn push(&mut self, pcm: &[u8]) -> Result<Option<String>> {
        let size = pcm.len().try_into()?;
        match unsafe { (self.model.decode)(self.handle.as_ptr(), pcm.as_ptr().cast(), size) } {
            0 => Ok(None),
            1 => self.report(self.model.result).map(Some),
            _ => anyhow::bail!("Vosk could not decode microphone input"),
        }
    }
    pub fn finish(&mut self) -> Result<String> {
        self.report(self.model.finish)
    }
    pub fn reset(&mut self) {
        unsafe { (self.model.reset)(self.handle.as_ptr()) }
    }
}
impl Drop for Decoder<'_> {
    fn drop(&mut self) {
        unsafe { (self.model.destroy)(self.handle.as_ptr()) }
    }
}
