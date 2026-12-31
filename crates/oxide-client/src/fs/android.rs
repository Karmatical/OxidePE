//! Android-specific filesystem support: resolves the app's internal data directory
//! and provides safe (non-fatal) file operations for read-only filesystems.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Instant;

static APP_DATA_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);
static USER_DATA_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);
static USER_DATA_ATTEMPTED: AtomicBool = AtomicBool::new(false);
static ANDROID_APP: Mutex<Option<winit::platform::android::activity::AndroidApp>> = Mutex::new(None);

/// The saves, texture packs and options folder created in shared storage, so the
/// player can reach it from a file manager (for example `/sdcard/OxidePE`).
const USER_DATA_FOLDER: &str = "OxidePE";

/// Initialize the Android app data path. Call this from `android_main` before
/// any file operations.
pub fn init(app: &winit::platform::android::activity::AndroidApp) {
    if let Ok(mut guard) = ANDROID_APP.lock() {
        *guard = Some(app.clone());
    }
    let internal = app.internal_data_path();
    if let Some(path) = internal.clone() {
        if let Ok(mut guard) = APP_DATA_PATH.lock() {
            *guard = Some(path);
        }
    }
    // R12: keep saves, options and packs in the app's external files folder
    // (Android/data/com.oxide.client/files), which needs no runtime storage
    // permission on API 19+ and is reachable through a file manager or USB.
    let external = app.external_data_path().filter(|path| writable_folder(path));
    let chosen = external.or_else(external_user_data_path);
    if let Some(path) = chosen {
        // R11 migration: carry data from the old internal folder (modern
        // Android) and the old shared /sdcard/OxidePE folder (older Android)
        // into the new location. This block can be removed once R11 is old.
        if let Some(internal) = &internal {
            if internal != &path {
                copy_missing(internal, &path);
            }
        }
        if let Some(shared) = shared_storage().map(|root| root.join(USER_DATA_FOLDER)) {
            if shared.is_dir() && shared != path {
                copy_missing(&shared, &path);
            }
        }
        if let Ok(mut guard) = USER_DATA_PATH.lock() {
            *guard = Some(path);
        }
    }
}

fn writable_folder(path: &Path) -> bool {
    if std::fs::create_dir_all(path).is_err() {
        return false;
    }
    let probe = path.join(".oxide-write-test");
    let ok = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

/// Returns the userdata folder in shared storage (saves, texturepacks, options.txt),
/// creating it if needed. `None` when shared storage is unavailable or unwritable,
/// in which case the internal data directory is used instead.
pub fn user_data_path() -> Option<PathBuf> {
    if let Some(p) = USER_DATA_PATH.lock().ok().and_then(|g| g.clone()) {
        return Some(p);
    }
    // Probing is a filesystem write, so try it once per process.
    if USER_DATA_ATTEMPTED.swap(true, Ordering::Relaxed) {
        return None;
    }
    let path = external_user_data_path()?;
    if let Ok(mut guard) = USER_DATA_PATH.lock() {
        *guard = Some(path.clone());
    }
    Some(path)
}

/// The shared storage root ("user documents"): `/sdcard`, or
/// `/storage/emulated/0` under newer releases.
fn shared_storage() -> Option<PathBuf> {
    ["/storage/emulated/0", "/sdcard", "/storage/sdcard0"]
        .into_iter()
        .map(PathBuf::from)
        .find(|path| path.is_dir())
}

/// Resolve, create and probe the OxidePE folder in shared storage.
fn external_user_data_path() -> Option<PathBuf> {
    let root = shared_storage()?.join(USER_DATA_FOLDER);
    std::fs::create_dir_all(&root).ok()?;
    // Android 4 grants shared-storage writes at install time; later releases may
    // refuse them without a runtime permission, so only use the folder if it works.
    let probe = root.join(".oxide-write-test");
    std::fs::write(&probe, b"").ok()?;
    let _ = std::fs::remove_file(&probe);
    Some(root)
}

/// Copy entries of `from` into `to` that `to` does not already have, so a fresh
/// shared folder starts with the data collected in internal storage.
fn copy_missing(from: &Path, to: &Path) {
    let Ok(entries) = std::fs::read_dir(from) else {
        return;
    };
    if std::fs::create_dir_all(to).is_err() {
        return;
    }
    for entry in entries.flatten() {
        let source = entry.path();
        let destination = to.join(entry.file_name());
        if destination.exists() {
            continue;
        }
        if source.is_dir() {
            copy_missing(&source, &destination);
        } else {
            let _ = std::fs::copy(&source, &destination);
        }
    }
}

/// Returns the app's internal data directory on Android, if available.
pub fn internal_data_path() -> Option<PathBuf> {
    if let Some(p) = APP_DATA_PATH.lock().ok().and_then(|g| g.clone()) {
        return Some(p);
    }
    // Fallback for the case init() was not called or returned None: use the
    // conventional Android internal data directory for this package.
    let fallback = PathBuf::from("/data/data/com.oxide.client/files");
    if fallback.exists() || std::fs::create_dir_all(&fallback).is_ok() {
        return Some(fallback);
    }
    None
}

/// Initialize from a raw path (for testing or when AndroidApp is not available).
pub fn set_internal_data_path(path: PathBuf) {
    if let Ok(mut guard) = APP_DATA_PATH.lock() {
        *guard = Some(path);
    }
}
/// Clone of the Android app handle, when available.
pub fn android_app() -> Option<winit::platform::android::activity::AndroidApp> {
    ANDROID_APP.lock().ok().and_then(|g| g.clone())
}

/// Whether the immersive-hide JNI has been applied since the window was last created.
static SYSTEM_UI_HIDDEN: AtomicBool = AtomicBool::new(false);
/// When the decor's system-ui visibility was last checked, so the safety net
/// polls once a second instead of attaching to the JVM on every frame.
static SYSTEM_UI_POLLED: Mutex<Option<Instant>> = Mutex::new(None);
/// While the soft keyboard is up the periodic check stands down: showing the
/// IME resets the decor visibility on its own (the bars come back over the
/// keyboard, which is normal), and re-applying flags under it stalls input
/// dispatch (ANR). `hide_soft_input` re-hides immediately instead.
static SOFT_INPUT_SHOWN: AtomicBool = AtomicBool::new(false);
static SOFT_INPUT_LAST: Mutex<Option<Instant>> = Mutex::new(None);
/// Hiding the IME is asynchronous: `hide_soft_input` asks Android to draw
/// the keyboard away, but it is still up for a while afterwards. Changing
/// window flags or the decor visibility during that window stalls input
/// dispatch on Android 4.4 (the native thread blocks in a syscall and
/// Android reports an ANR), so a re-hide after the keyboard is deferred
/// until it has been down this long; the periodic check then applies it.
static SOFT_INPUT_HIDDEN_AT: Mutex<Option<Instant>> = Mutex::new(None);

/// Tell `hide_system_ui` to apply the immersive flags again. Called when the
/// window loses focus or regains it, so the bars stay hidden in game without
/// touching the window flags on every frame (which stalls presenting on
/// Android 4.4 and left a black surface).
pub fn system_ui_may_show() {
    SYSTEM_UI_HIDDEN.store(false, Ordering::SeqCst);
}

/// Re-apply the hide flags, but only if the bars are actually visible
/// again. Showing or hiding the soft keyboard makes Android restore them
/// with no focus change, so this runs from `about_to_wait` as a throttled
/// safety net (at most once a second) — but a blind re-apply on a timer
/// relayouts the window every second, which on Android 4.4 shrinks the
/// surface to 1x1 and blacks the game out. Reading the current visibility
/// with `getSystemUiVisibility` has no side effects, so while the bars stay
/// hidden this does nothing at all.
pub fn hide_system_ui_if_stale() {
    if SOFT_INPUT_SHOWN.load(Ordering::SeqCst)
        && SOFT_INPUT_LAST
            .lock()
            .ok()
            .and_then(|g| *g)
            .is_none_or(|last| last.elapsed() < std::time::Duration::from_secs(30))
    {
        return;
    }
    // The IME animates away after `hide_soft_input`: keep hands off the
    // window flags until it is fully down.
    if SOFT_INPUT_HIDDEN_AT
        .lock()
        .ok()
        .and_then(|g| *g)
        .is_some_and(|at| at.elapsed() < std::time::Duration::from_secs(2))
    {
        return;
    }
    let stale = SYSTEM_UI_POLLED
        .lock()
        .ok()
        .and_then(|g| *g)
        .is_none_or(|last| last.elapsed() >= std::time::Duration::from_secs(1));
    if !stale {
        return;
    }
    // Stamp the check itself, not just an applied hide: while the bars stay
    // hidden nothing calls hide_system_ui, and without this the JNI query ran
    // on every wake of the event loop after the first second.
    if let Ok(mut last) = SYSTEM_UI_POLLED.lock() {
        *last = Some(Instant::now());
    }
    if system_ui_visible() {
        SYSTEM_UI_HIDDEN.store(false, Ordering::SeqCst);
        hide_system_ui();
    }
}

/// Whether any hide flag is currently clear, i.e. a bar is showing.
/// Best-effort: `None` on any JNI failure, treated as hidden so the check
/// never churns the window flags over a transient error.
fn system_ui_visible() -> bool {
    let Some(app) = android_app() else { return false; };
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    vm.attach_current_thread(|env| -> Result<bool, jni::errors::Error> {
        use jni::objects::{JObject, JValue};
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as jni::sys::jobject) };
        let window = env
            .call_method(
                &activity,
                jni::jni_str!("getWindow"),
                jni::jni_sig!("()Landroid/view/Window;"),
                &[],
            )
            .and_then(|v| v.l())?;
        let decor = env
            .call_method(
                &window,
                jni::jni_str!("getDecorView"),
                jni::jni_sig!("()Landroid/view/View;"),
                &[],
            )
            .and_then(|v| v.l())?;
        let visibility = env
            .call_method(
                &decor,
                jni::jni_str!("getSystemUiVisibility"),
                jni::jni_sig!("()I"),
                &[],
            )
            .and_then(|v| v.i())?;
        // HIDDEN = FULLSCREEN (0x4) | HIDE_NAVIGATION (0x2); bars show when either clears.
        Ok(visibility & 0x6 != 0x6)
    })
    .unwrap_or(false)
}

/// Hide the status and navigation bars (immersive sticky mode) on Android.
///
/// Runs on focus/resume, not per frame: changing window flags or the decor's
/// system-ui visibility every frame relayouts the window and, on the oldest
/// supported devices, stops the surface from ever presenting (black screen).
/// The manifest requests the immersive theme too, so the bars never cover
/// the game even before this runs.
pub fn hide_system_ui() {
    if SYSTEM_UI_HIDDEN.load(Ordering::SeqCst) {
        return;
    }
    // Never churn window flags while the soft keyboard is up or still
    // animating away: on Android 4.4 that stalls input dispatch (ANR).
    // The periodic check in `about_to_wait` re-hides once it is down.
    if SOFT_INPUT_SHOWN.load(Ordering::SeqCst)
        || SOFT_INPUT_HIDDEN_AT
            .lock()
            .ok()
            .and_then(|g| *g)
            .is_some_and(|at| at.elapsed() < std::time::Duration::from_secs(2))
    {
        return;
    }
    let Some(app) = android_app() else { return; };
    // Never call `app.set_window_flags()` from here: this runs inside winit's
    // Android event callback, which holds android-activity's inner RwLock for
    // reading, while set_window_flags takes the write side on the same thread,
    // deadlocking until Android kills the app with an ANR. The immersive flags
    // below (and the manifest theme) do the work without that lock.
    SYSTEM_UI_HIDDEN.store(true, Ordering::SeqCst);

    // JNI: setSystemUiVisibility with immersive sticky flags.
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    let _ = vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
        use jni::objects::{JObject, JValue};
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as jni::sys::jobject) };
        let window = env
            .call_method(
                &activity,
                jni::jni_str!("getWindow"),
                jni::jni_sig!("()Landroid/view/Window;"),
                &[],
            )
            .and_then(|v| v.l())?;
        let decor = env
            .call_method(
                &window,
                jni::jni_str!("getDecorView"),
                jni::jni_sig!("()Landroid/view/View;"),
                &[],
            )
            .and_then(|v| v.l())?;
        // SYSTEM_UI_FLAG_FULLSCREEN | HIDE_NAVIGATION | LAYOUT_STABLE |
        // LAYOUT_HIDE_NAVIGATION | LAYOUT_FULLSCREEN | IMMERSIVE_STICKY
        let flags: i32 = 0x00000004 | 0x00000002 | 0x00000100 | 0x00000200 | 0x00000400 | 0x00001000;
        let _ = env.call_method(
            &decor,
            jni::jni_str!("setSystemUiVisibility"),
            jni::jni_sig!("(I)V"),
            &[JValue::Int(flags)],
        );
        Ok(())
    });
}

/// Whether the game last asked Android to show the soft keyboard.
pub fn soft_input_shown() -> bool {
    SOFT_INPUT_SHOWN.load(Ordering::SeqCst)
}

/// The soft keyboard's height in physical pixels, 0 when it is down.
/// `View.getRootWindowInsets().getInsets(WindowInsets.Type.ime())` on API 30+,
/// falling back to the pre-30 `getSystemWindowInsetBottom` on the decor
/// view. Best effort: 0 on any failure. Called once per frame from the
/// game's frame loop, and only while its chat is open; it reads the
/// current inset, it does not resize anything.
pub fn soft_input_height() -> u32 {
    // The chat polls this every frame while it is open. Crossing JNI for the
    // inset at 60 Hz costs more than the keyboard animation needs, so reuse
    // the last answer for 50 ms; showing or hiding the IME is still noticed
    // within a few frames.
    static CACHE: Mutex<Option<(Instant, u32)>> = Mutex::new(None);
    if let Ok(mut cache) = CACHE.lock() {
        if let Some((at, height)) = *cache
            && at.elapsed() < std::time::Duration::from_millis(50)
        {
            return height;
        }
        let height = query_soft_input_height();
        *cache = Some((Instant::now(), height));
        height
    } else {
        query_soft_input_height()
    }
}

fn query_soft_input_height() -> u32 {
    let Some(app) = android_app() else { return 0; };
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    let Ok(result) = vm.attach_current_thread(|env| -> Result<i32, jni::errors::Error> {
        use jni::objects::{JObject, JValue};
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as jni::sys::jobject) };
        let decor = env
            .call_method(
                &activity,
                jni::jni_str!("getWindow"),
                jni::jni_sig!("()Landroid/view/Window;"),
                &[],
            )
            .and_then(|v| v.l())?;
        let decor = env
            .call_method(
                &decor,
                jni::jni_str!("getDecorView"),
                jni::jni_sig!("()Landroid/view/View;"),
                &[],
            )
            .and_then(|v| v.l())?;
        // API 30+: the IME inset. The Type constant is read from the class
        // so a too-old runtime fails this lookup, not the process.
        let insets = env
            .call_method(
                &decor,
                jni::jni_str!("getRootWindowInsets"),
                jni::jni_sig!("()Landroid/view/WindowInsets;"),
                &[],
            )
            .and_then(|v| v.l())?;
        if insets.is_null() {
            return Ok(0);
        }
        let ime_type = env
            .get_static_field(
                jni::jni_str!("android/view/WindowInsets$Type"),
                jni::jni_str!("ime"),
                jni::jni_sig!("I"),
            )
            .and_then(|v| v.i())?;
        let ime = env
            .call_method(
                &insets,
                jni::jni_str!("getInsets"),
                jni::jni_sig!("(I)Landroid/graphics/Insets;"),
                &[JValue::Int(ime_type)],
            )
            .and_then(|v| v.l())?;
        if ime.is_null() {
            return Ok(0);
        }
        let bottom = env
            .get_field(&ime, jni::jni_str!("bottom"), jni::jni_sig!("I"))
            .and_then(|v| v.i())?;
        Ok(bottom)
    }) else {
        return legacy_soft_input_height();
    };
    i32::max(result, 0) as u32
}

/// The pre-API-30 fallback: the decor view's bottom system inset. On a
/// fullscreen immersive window this is the navigation-bar height, not the
/// keyboard's, so it feeds the writing state only on old devices.
fn legacy_soft_input_height() -> u32 {
    let Some(app) = android_app() else { return 0; };
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    let Ok(result) = vm.attach_current_thread(|env| -> Result<i32, jni::errors::Error> {
        use jni::objects::{JObject, JValue};
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as jni::sys::jobject) };
        let decor = env
            .call_method(
                &activity,
                jni::jni_str!("getWindow"),
                jni::jni_sig!("()Landroid/view/Window;"),
                &[],
            )
            .and_then(|v| v.l())?;
        let decor = env
            .call_method(
                &decor,
                jni::jni_str!("getDecorView"),
                jni::jni_sig!("()Landroid/view/View;"),
                &[],
            )
            .and_then(|v| v.l())?;
        let bottom = env
            .call_method(
                &decor,
                jni::jni_str!("getSystemWindowInsetBottom"),
                jni::jni_sig!("()I"),
                &[],
            )
            .and_then(|v| v.i())?;
        Ok(bottom)
    }) else {
        return 0;
    };
    i32::max(result, 0) as u32
}

/// Ask Android to show the soft keyboard.
///
/// winit's implicit show only wins when the input method is already showing
/// or a view has focus, which a NativeActivity surface usually lacks, so
/// also ask InputMethodManager explicitly (non-implicit, flag 0) and make
/// sure the decor view takes focus first. Best effort: failure just leaves
/// the hardware-keyboard expectation, as before.
pub fn show_soft_input() {
    SOFT_INPUT_SHOWN.store(true, Ordering::SeqCst);
    if let Ok(mut last) = SOFT_INPUT_LAST.lock() {
        *last = Some(Instant::now());
    }
    if let Ok(mut hidden) = SOFT_INPUT_HIDDEN_AT.lock() {
        *hidden = None;
    }
    let Some(app) = android_app() else { return; };
    app.show_soft_input(false);
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    let _ = vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
        use jni::objects::{JObject, JValue};
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as jni::sys::jobject) };
        let Ok(name) = env.new_string("input_method") else { return Ok(()); };
        let Ok(imm) = env
            .call_method(
                &activity,
                jni::jni_str!("getSystemService"),
                jni::jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
                &[JValue::Object(&name)],
            )
            .and_then(|v| v.l())
        else {
            return Ok(());
        };
        let decor = env
            .call_method(
                &activity,
                jni::jni_str!("getWindow"),
                jni::jni_sig!("()Landroid/view/Window;"),
                &[],
            )
            .and_then(|v| v.l())
            .and_then(|window| {
                env.call_method(
                    &window,
                    jni::jni_str!("getDecorView"),
                    jni::jni_sig!("()Landroid/view/View;"),
                    &[],
                )
            })
            .and_then(|v| v.l());
        let Ok(decor) = decor else { return Ok(()); };
        let _ = env.call_method(
            &decor,
            jni::jni_str!("requestFocus"),
            jni::jni_sig!("()Z"),
            &[],
        );
        let _ = env.call_method(
            &imm,
            jni::jni_str!("showSoftInput"),
            jni::jni_sig!("(Landroid/view/View;I)Z"),
            &[JValue::Object(&decor), JValue::Int(0)],
        );
        Ok(())
    });
}

/// Ask Android to hide the soft keyboard.
pub fn hide_soft_input() {
    let shown = SOFT_INPUT_SHOWN.swap(false, Ordering::SeqCst);
    // Hiding the IME restores the bars, but the keyboard animates away
    // asynchronously: re-hiding its flags right away stalls input dispatch
    // (ANR). Mark the bars owed and stamp when the hide began; the periodic
    // check re-hides once the keyboard is fully down. Skipped when the
    // keyboard was never shown, so ordinary menu taps don't churn flags.
    if shown {
        SYSTEM_UI_HIDDEN.store(false, Ordering::SeqCst);
        if let Ok(mut hidden) = SOFT_INPUT_HIDDEN_AT.lock() {
            *hidden = Some(Instant::now());
        }
    }
    let Some(app) = android_app() else { return; };
    app.hide_soft_input(false);
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    let _ = vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
        use jni::objects::{JObject, JValue};
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as jni::sys::jobject) };
        let Ok(name) = env.new_string("input_method") else { return Ok(()); };
        let Ok(imm) = env
            .call_method(
                &activity,
                jni::jni_str!("getSystemService"),
                jni::jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
                &[JValue::Object(&name)],
            )
            .and_then(|v| v.l())
        else {
            return Ok(());
        };
        let token = env
            .call_method(
                &activity,
                jni::jni_str!("getWindow"),
                jni::jni_sig!("()Landroid/view/Window;"),
                &[],
            )
            .and_then(|v| v.l())
            .and_then(|window| {
                env.call_method(
                    &window,
                    jni::jni_str!("getDecorView"),
                    jni::jni_sig!("()Landroid/view/View;"),
                    &[],
                )
            })
            .and_then(|v| v.l())
            .and_then(|decor| {
                env.call_method(
                    &decor,
                    jni::jni_str!("getWindowToken"),
                    jni::jni_sig!("()Landroid/os/IBinder;"),
                    &[],
                )
            })
            .and_then(|v| v.l());
        let Ok(token) = token else { return Ok(()); };
        let _ = env.call_method(
            &imm,
            jni::jni_str!("hideSoftInputFromWindow"),
            jni::jni_sig!("(Landroid/os/IBinder;I)Z"),
            &[JValue::Object(&token), JValue::Int(0)],
        );
        Ok(())
    });
}


/// Finish the native Activity from the background-exit path. Without this the
/// stopped task stays in recents after `event_loop.exit()` has ended the native
/// thread; reopening it resumes a dead NativeActivity and the app closes once
/// before the next launch works. `OxideActivity.quit` calls finishAndRemoveTask
/// (API 21+) or finish (API 19) on the UI thread.
pub fn finish_activity() {
    let Some(app) = android_app() else { return; };
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    let _ = vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
        use jni::objects::JObject;
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as jni::sys::jobject) };
        env.call_method(
            &activity,
            jni::jni_str!("quit"),
            jni::jni_sig!("()V"),
            &[],
        )?;
        Ok(())
    });
}

/// Open Android's Storage Access Framework file picker for a texture pack.
/// `OxideActivity.pickPack` does the UI-thread work and copies the chosen
/// stream to `files/pack-import.tmp`; the result arrives through
/// `take_picked_pack` on a later frame, needing no storage permission.
pub fn pick_texture_pack() -> anyhow::Result<()> {
    let app = android_app().ok_or_else(|| anyhow::anyhow!("Android app is not ready"))?;
    if let Some(dir) = internal_data_path() {
        let _ = std::fs::remove_file(dir.join("pack-pick-result.txt"));
        let _ = std::fs::remove_file(dir.join("pack-pick-result.txt.tmp"));
    }
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
        use jni::objects::JObject;
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as jni::sys::jobject) };
        env.call_method(
            &activity,
            jni::jni_str!("pickPack"),
            jni::jni_sig!("()V"),
            &[],
        )?;
        Ok(())
    })?;
    Ok(())
}

/// Poll for the picker's asynchronous result. `None` means still waiting;
/// `Ok(None)` means the player cancelled; `Ok(Some((temp, name)))` is the
/// copied ZIP in internal storage and its display name from the provider.
pub fn take_picked_pack() -> Option<anyhow::Result<Option<(PathBuf, String)>>> {
    let dir = internal_data_path()?;
    let result = dir.join("pack-pick-result.txt");
    let text = std::fs::read_to_string(&result).ok()?;
    let _ = std::fs::remove_file(&result);
    let text = text.trim_end_matches(['\r', '\n']);
    if text == "CANCEL" {
        return Some(Ok(None));
    }
    if let Some(rest) = text.strip_prefix("ERROR:") {
        return Some(Err(anyhow::anyhow!(rest.trim().to_owned())));
    }
    if let Some(name) = text.strip_prefix("OK\n") {
        let temp = dir.join("pack-import.tmp");
        if temp.is_file() {
            return Some(Ok(Some((temp, name.trim().to_owned()))));
        }
        return Some(Err(anyhow::anyhow!("the picked file was empty")));
    }
    // A partially written result should not be consumed; leave it for next frame.
    None
}


/// Open the Storage Access Framework picker for a world ZIP.
pub fn pick_world_import() -> anyhow::Result<()> {
    let app = android_app().ok_or_else(|| anyhow::anyhow!("Android app is not ready"))?;
    if let Some(dir) = internal_data_path() {
        let _ = std::fs::remove_file(dir.join("world-import-result.txt"));
        let _ = std::fs::remove_file(dir.join("world-import-result.txt.tmp"));
        let _ = std::fs::remove_file(dir.join("world-import.tmp"));
    }
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
        use jni::objects::JObject;
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as jni::sys::jobject) };
        env.call_method(
            &activity,
            jni::jni_str!("pickWorldImport"),
            jni::jni_sig!("()V"),
            &[],
        )?;
        Ok(())
    })?;
    Ok(())
}

/// Poll for the world-import picker result, same contract as `take_picked_pack`.
pub fn take_picked_world_import() -> Option<anyhow::Result<Option<(PathBuf, String)>>> {
    let dir = internal_data_path()?;
    let result = dir.join("world-import-result.txt");
    let text = std::fs::read_to_string(&result).ok()?;
    let _ = std::fs::remove_file(&result);
    let text = text.trim_end_matches(['\r', '\n']);
    if text == "CANCEL" {
        return Some(Ok(None));
    }
    if let Some(rest) = text.strip_prefix("ERROR:") {
        return Some(Err(anyhow::anyhow!(rest.trim().to_owned())));
    }
    if let Some(name) = text.strip_prefix("OK\n") {
        let temp = dir.join("world-import.tmp");
        if temp.is_file() {
            return Some(Ok(Some((temp, name.trim().to_owned()))));
        }
        return Some(Err(anyhow::anyhow!("the picked world file was empty")));
    }
    None
}

/// Ask Android to save `source` to a user-chosen document (Save As picker).
pub fn pick_world_export(source: &Path, suggested_name: &str) -> anyhow::Result<()> {
    let app = android_app().ok_or_else(|| anyhow::anyhow!("Android app is not ready"))?;
    if let Some(dir) = internal_data_path() {
        let _ = std::fs::remove_file(dir.join("world-export-result.txt"));
        let _ = std::fs::remove_file(dir.join("world-export-result.txt.tmp"));
    }
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
        use jni::objects::JObject;
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as jni::sys::jobject) };
        let source = env.new_string(source.to_string_lossy())?;
        let name = env.new_string(suggested_name)?;
        env.call_method(
            &activity,
            jni::jni_str!("exportWorld"),
            jni::jni_sig!("(Ljava/lang/String;Ljava/lang/String;)V"),
            &[
                jni::objects::JValue::Object(&source),
                jni::objects::JValue::Object(&name),
            ],
        )?;
        Ok(())
    })?;
    Ok(())
}

/// Poll for the export picker's result. `None` while the picker is still open;
/// `Some(Ok(true))` saved, `Some(Ok(false))` cancelled, `Some(Err)` failed.
pub fn take_world_export_result() -> Option<anyhow::Result<bool>> {
    let dir = internal_data_path()?;
    let result = dir.join("world-export-result.txt");
    let text = std::fs::read_to_string(&result).ok()?;
    let _ = std::fs::remove_file(&result);
    let text = text.trim_end_matches(['\r', '\n']);
    if text == "CANCEL" {
        return Some(Ok(false));
    }
    if let Some(rest) = text.strip_prefix("ERROR:") {
        return Some(Err(anyhow::anyhow!(rest.trim().to_owned())));
    }
    if text == "OK" {
        return Some(Ok(true));
    }
    None
}
