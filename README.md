<p align="center">
  <img src="assets/oxide-logo.png" alt="Oxide" width="420">
</p>

##
**OxidePE** is a fork of the Oxide Client for Beta 1.7.3 aiming at older legacy android devices



## Download

For the APKs check the
[releases page](https://github.com/Karmatical/OxidePE/releases)

## Development (Linux)

### Building the APK

Requirements:
- Rust with the Android targets (`rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android`)
- Android NDK r25c, set as `ANDROID_NDK_HOME` or `ANDROID_NDK_ROOT` (or installed under `$ANDROID_HOME/ndk`). The armeabi-v7a target is built at API 19, and NDK r26 and newer no longer ship API 19 toolchains.
- Android SDK build-tools and a platform, set as `ANDROID_HOME` or `ANDROID_SDK_ROOT`

Run from the project root:
```bash
./scripts/build-android.sh
```

The script builds `arm64-v8a`, `armeabi-v7a`, `x86` and `x86_64`, aligns the
libraries and signs `target/android/oxide-client-signed.apk` with a debug keystore.
Uninstall any copy signed with a different key before installing a new build.

### For testing in a physical device

Setup:
1. Clone this repository in your IDE
2. Install **Android Debug Bridge (ADB)**
3. Connect your mobile device through a **USB Port** in your computer
4. Enable [**Developer Mode**](developer.android.com/studio/debug/dev-options) in your mobile device configuration
5. Then, enable **Developer Options > USB Debugging**
6. Start the **ADB** Server by running `adb start-server` in linux
7. Check if your device is infact connected using `adb devices`. This should output a list of connected devices.

Build and install:
```bash
./scripts/build-android.sh
adb install -r target/android/oxide-client-signed.apk
```

If everything works, the device will have a new application installed.

## Credits

Oxide Client is not affiliated with Mojang or Microsoft. In-game credits for
contributors, Rei's Minimap, Minecraft and its music are under
**Options > Oxide Settings > Credits**.

> [!NOTE]
> Development is AI-assisted, but the final product is reviewed and tested by experienced human programmers.

