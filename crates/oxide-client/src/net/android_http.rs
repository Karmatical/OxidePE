//! HTTPS for Android through the platform's own `HttpURLConnection`.
//!
//! The game has no Java code of its own, so this uses the JNI bridge that the
//! Android system-UI helpers already use and calls the standard Java
//! networking classes. That keeps TLS, the system trust store, proxy and VPN
//! handling in Android instead of shipping a second TLS stack in the APK.
//! Android 7.1.1+ trusts Let's Encrypt's current chain; Android 4.4-7.0 lack
//! the ISRG roots and fall back to the cached catalogue when one exists.

use anyhow::{Context, Result, ensure};
use jni::objects::JValue;

/// Fetch one HTTPS document on a background thread, capped at `limit` bytes.
pub(crate) fn get(url: &str, limit: usize) -> Result<Vec<u8>> {
    ensure!(
        url.starts_with("https://"),
        "Android system HTTPS only accepts https URLs"
    );
    let app =
        crate::fs::android::android_app().context("Android app handle is not initialized")?;
    // SAFETY: `vm_as_ptr` belongs to the running Android activity; JavaVM is
    // only used for this attached call.
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    vm.attach_current_thread(|env| -> Result<Vec<u8>> {
        let url_str = env.new_string(url)?;
        let url_obj = env.new_object(
            jni::jni_str!("java/net/URL"),
            jni::jni_sig!("(Ljava/lang/String;)V"),
            &[JValue::Object(&url_str)],
        )?;
        let conn = env
            .call_method(
                &url_obj,
                jni::jni_str!("openConnection"),
                jni::jni_sig!("()Ljava/net/URLConnection;"),
                &[],
            )
            .and_then(|v| v.l())?;
        // The server list is interactive, so fail within the same bound as the
        // desktop client instead of letting a dead network stall a worker.
        let timeout = 15_000;
        let _ = env.call_method(
            &conn,
            jni::jni_str!("setConnectTimeout"),
            jni::jni_sig!("(I)V"),
            &[JValue::Int(timeout)],
        );
        let _ = env.call_method(
            &conn,
            jni::jni_str!("setReadTimeout"),
            jni::jni_sig!("(I)V"),
            &[JValue::Int(timeout)],
        );
        let ua_key = env.new_string("User-Agent")?;
        let ua_value = env.new_string("OxideClient/0.1")?;
        let accept_key = env.new_string("Accept")?;
        let accept_value = env.new_string("application/json")?;
        let _ = env.call_method(
            &conn,
            jni::jni_str!("setRequestProperty"),
            jni::jni_sig!("(Ljava/lang/String;Ljava/lang/String;)V"),
            &[
                JValue::Object(&ua_key),
                JValue::Object(&ua_value),
            ],
        );
        let _ = env.call_method(
            &conn,
            jni::jni_str!("setRequestProperty"),
            jni::jni_sig!("(Ljava/lang/String;Ljava/lang/String;)V"),
            &[
                JValue::Object(&accept_key),
                JValue::Object(&accept_value),
            ],
        );
        let code = env
            .call_method(
                &conn,
                jni::jni_str!("getResponseCode"),
                jni::jni_sig!("()I"),
                &[],
            )?
            .i()?;
        ensure!(code == 200, "HTTPS server answered HTTP {code}");
        let input = env
            .call_method(
                &conn,
                jni::jni_str!("getInputStream"),
                jni::jni_sig!("()Ljava/io/InputStream;"),
                &[],
            )
            .and_then(|v| v.l())?;
        const CHUNK: usize = 16 * 1024;
        let buffer = env.byte_array_from_slice(&[0u8; CHUNK])?;
        let mut data = Vec::new();
        loop {
            let read = env
                .call_method(
                    &input,
                    jni::jni_str!("read"),
                    jni::jni_sig!("([BII)I"),
                    &[
                        JValue::Object(&buffer),
                        JValue::Int(0),
                        JValue::Int(CHUNK as i32),
                    ],
                )?
                .i()?;
            if read < 0 {
                break;
            }
            let read = read as usize;
            ensure!(read <= CHUNK, "HTTPS stream returned an invalid length");
            ensure!(
                data.len() + read <= limit,
                "HTTPS response is too large"
            );
            if read == 0 {
                continue;
            }
            let chunk = env.convert_byte_array(&buffer)?;
            data.extend_from_slice(&chunk[..read]);
        }
        let _ = env.call_method(&input, jni::jni_str!("close"), jni::jni_sig!("()V"), &[]);
        let _ = env.call_method(&conn, jni::jni_str!("disconnect"), jni::jni_sig!("()V"), &[]);
        Ok(data)
    })
    .context("Android HTTPS request failed")
}
