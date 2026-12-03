//! The FigCraft plugin ABI (plugin API 7): the host functions a module may import from `figcraft`.
//!
//! Every value crosses the boundary as UTF-8 bytes in the plugin's own linear memory; the host
//! keeps one reply buffer per call, so a function that answers (`call`, `selection`, `reply_len`…)
//! is followed by [`reply_string`]. See `docs/plugins.md` in the FigCraft repository.

use serde_json::Value;

#[cfg(target_arch = "wasm32")]
mod sys {
    #[link(wasm_import_module = "figcraft")]
    unsafe extern "C" {
        pub fn call(cmd: *const u8, cmd_len: usize, params: *const u8, params_len: usize) -> i32;
        pub fn selection() -> i32;
        pub fn reply_len() -> i32;
        pub fn reply_read(ptr: *mut u8, len: usize) -> i32;
        pub fn log(ptr: *const u8, len: usize);
        pub fn notify(ptr: *const u8, len: usize);
        pub fn set_output(ptr: *const u8, len: usize);
        pub fn ui_show(ptr: *const u8, len: usize) -> i32;
        pub fn ui_close();
        pub fn setting_get(key: *const u8, key_len: usize) -> i32;
        pub fn setting_set(key: *const u8, key_len: usize, value: *const u8, value_len: usize) -> i32;
        pub fn setting_delete(key: *const u8, key_len: usize);
        pub fn save_file(
            name: *const u8,
            name_len: usize,
            mime: *const u8,
            mime_len: usize,
            data: *const u8,
            data_len: usize,
        ) -> i32;
    }
}

/// Run FigCraft command `cmd` with `params`, returning its JSON result.
#[cfg(target_arch = "wasm32")]
pub fn call(cmd: &str, params: &Value) -> Result<Value, String> {
    let text = serde_json::to_string(params).map_err(|e| e.to_string())?;
    // SAFETY: both slices are alive for the call; the host reads exactly their lengths.
    let status = unsafe { sys::call(cmd.as_ptr(), cmd.len(), text.as_ptr(), text.len()) };
    let answer = reply_string();
    if status != 0 {
        return Err(answer);
    }
    if answer.trim().is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_str(&answer).map_err(|e| format!("`{cmd}` answered {e}: {answer}"))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn call(cmd: &str, params: &Value) -> Result<Value, String> {
    let _ = (cmd, params);
    Err(String::from("not running inside FigCraft"))
}

/// The host's reply buffer as bytes.
#[cfg(target_arch = "wasm32")]
pub fn reply_bytes() -> Vec<u8> {
    // SAFETY: the buffer is allocated with the length the host reports, and the host writes at
    // most that many bytes into it.
    let len = usize::try_from(unsafe { sys::reply_len() }).unwrap_or(0);
    let mut buf = vec![0u8; len];
    if len == 0 {
        return buf;
    }
    let got = unsafe { sys::reply_read(buf.as_mut_ptr(), buf.len()) };
    buf.truncate(usize::try_from(got).unwrap_or(0));
    buf
}

#[cfg(not(target_arch = "wasm32"))]
pub fn reply_bytes() -> Vec<u8> {
    b"not running inside FigCraft".to_vec()
}

pub fn reply_string() -> String {
    String::from_utf8_lossy(&reply_bytes()).into_owned()
}

/// The selected layer ids, read now rather than from the run's input.
#[cfg(target_arch = "wasm32")]
pub fn selection() -> Vec<u64> {
    // SAFETY: `selection` takes no arguments and only fills the reply buffer.
    unsafe { sys::selection() };
    let text = reply_string();
    serde_json::from_str::<Vec<Value>>(&text)
        .map(|ids| ids.iter().filter_map(Value::as_u64).collect())
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn selection() -> Vec<u64> {
    Vec::new()
}

pub fn log(line: &str) {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: the line is a live slice the host copies out.
    unsafe {
        sys::log(line.as_ptr(), line.len())
    };
    #[cfg(not(target_arch = "wasm32"))]
    let _ = line;
}

pub fn notify(message: &str) {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: the message is a live slice the host copies out.
    unsafe {
        sys::notify(message.as_ptr(), message.len())
    };
    #[cfg(not(target_arch = "wasm32"))]
    let _ = message;
}

/// The run's result: JSON text, or the message that fails the run.
pub fn set_output(text: &str) {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: the text is a live slice the host copies out.
    unsafe {
        sys::set_output(text.as_ptr(), text.len())
    };
    #[cfg(not(target_arch = "wasm32"))]
    let _ = text;
}

/// Show (or replace) the plugin's panel.
#[cfg(target_arch = "wasm32")]
pub fn ui_show(spec: &Value) -> Result<(), String> {
    let text = serde_json::to_string(spec).map_err(|e| e.to_string())?;
    // SAFETY: the spec is a live slice the host copies out.
    let status = unsafe { sys::ui_show(text.as_ptr(), text.len()) };
    if status == 0 {
        Ok(())
    } else {
        Err(reply_string())
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn ui_show(spec: &Value) -> Result<(), String> {
    let _ = spec;
    Err(String::from("not running inside FigCraft"))
}

pub fn ui_close() {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: no arguments, no memory involved.
    unsafe {
        sys::ui_close()
    };
}

#[cfg(target_arch = "wasm32")]
pub fn setting_get(key: &str) -> Option<Value> {
    // SAFETY: the key is a live slice; the reply holds the value.
    let status = unsafe { sys::setting_get(key.as_ptr(), key.len()) };
    if status != 0 {
        return None;
    }
    serde_json::from_str(&reply_string()).ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn setting_get(key: &str) -> Option<Value> {
    let _ = key;
    None
}

#[cfg(target_arch = "wasm32")]
pub fn setting_set(key: &str, value: &Value) -> Result<(), String> {
    let text = serde_json::to_string(value).map_err(|e| e.to_string())?;
    // SAFETY: both slices are live for the call.
    let status = unsafe { sys::setting_set(key.as_ptr(), key.len(), text.as_ptr(), text.len()) };
    if status == 0 {
        Ok(())
    } else {
        Err(reply_string())
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn setting_set(key: &str, value: &Value) -> Result<(), String> {
    let _ = (key, value);
    Err(String::from("not running inside FigCraft"))
}

/// Offer a file to save: FigCraft asks the user where it goes once the run succeeds. Needs
/// `"api": 4` and `permissions.saveFile`; the plugin never learns a path.
#[cfg(target_arch = "wasm32")]
pub fn save_file(name: &str, mime: &str, data: &[u8]) -> Option<String> {
    // SAFETY: all three slices are live for the call; the host copies out of them.
    let status = unsafe {
        sys::save_file(
            name.as_ptr(),
            name.len(),
            mime.as_ptr(),
            mime.len(),
            data.as_ptr(),
            data.len(),
        )
    };
    if status == 0 {
        Some(name.to_string())
    } else {
        None
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_file(name: &str, mime: &str, data: &[u8]) -> Option<String> {
    let _ = (name, mime, data);
    None
}

pub fn setting_delete(key: &str) {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: the key is a live slice.
    unsafe {
        sys::setting_delete(key.as_ptr(), key.len())
    };
    #[cfg(not(target_arch = "wasm32"))]
    let _ = key;
}
