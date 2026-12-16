//! FormTray's engine inside the Android app. The Kotlin side calls `Native.start` once with the app's files folder
//! and the Keystore-unwrapped data key, then `Native.call` with an engine command and its JSON arguments, the same
//! commands the desktop window sends through `formtray_core::ops`. Every answer is JSON: `{"ok": value}` or
//! `{"error": "plain words"}`.

use std::path::Path;
use std::sync::{Mutex, OnceLock};

use formtray_core::{ops, Engine};
use jni::objects::{JByteArray, JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;
use serde_json::{json, Value};

static ENGINE: OnceLock<Mutex<Engine>> = OnceLock::new();
static STARTING: Mutex<()> = Mutex::new(());

fn text(env: &mut JNIEnv, given: &JString) -> String {
    env.get_string(given).map(Into::into).unwrap_or_default()
}

fn reply(env: &mut JNIEnv, answer: Result<Value, String>) -> jstring {
    let body = match answer {
        Ok(v) => json!({ "ok": v }),
        Err(e) => json!({ "error": e }),
    };
    env.new_string(body.to_string()).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

fn start(home: &str, key: &[u8]) -> Result<Value, String> {
    let _once = STARTING.lock().unwrap_or_else(|p| p.into_inner());
    if ENGINE.get().is_some() {
        return Ok(json!({ "started": false }));
    }
    let home = Path::new(home);
    if !home.is_absolute() {
        return Err("the app's files folder is not an absolute path".into());
    }
    for (name, folder) in [("HOME", home.to_path_buf()), ("XDG_CONFIG_HOME", home.join("config")), ("XDG_DATA_HOME", home.join("data")), ("XDG_CACHE_HOME", home.join("cache"))] {
        std::fs::create_dir_all(&folder).map_err(|e| format!("{} cannot be made: {e}", folder.display()))?;
        std::env::set_var(name, &folder);
    }
    ops::configure_secrets(Some(key))?;
    let _ = ENGINE.set(Mutex::new(Engine::new()));
    Ok(json!({ "started": true }))
}

fn call(cmd: &str, args: &Value) -> Result<Value, String> {
    let engine = ENGINE.get().ok_or("FormTray's engine has not started")?;
    let plan = {
        let mut held = engine.lock().unwrap_or_else(|p| p.into_inner());
        ops::plan(&mut held, cmd, args)?
    };
    ops::finish(plan)
}

#[no_mangle]
pub extern "system" fn Java_ai_nodemode_formtray_Native_start<'local>(mut env: JNIEnv<'local>, _class: JClass<'local>, home: JString<'local>, key: JByteArray<'local>) -> jstring {
    let home = text(&mut env, &home);
    let mut raw = env.convert_byte_array(&key).unwrap_or_default();
    let answer = if raw.len() == 32 { start(&home, &raw) } else { Err("the Android data key is missing or has the wrong size".into()) };
    raw.fill(0);
    reply(&mut env, answer)
}

#[no_mangle]
pub extern "system" fn Java_ai_nodemode_formtray_Native_call<'local>(mut env: JNIEnv<'local>, _class: JClass<'local>, cmd: JString<'local>, args: JString<'local>) -> jstring {
    let cmd = text(&mut env, &cmd);
    let args = serde_json::from_str(&text(&mut env, &args)).unwrap_or(Value::Null);
    let answer = call(&cmd, &args);
    reply(&mut env, answer)
}
