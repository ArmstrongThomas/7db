# Android Build & Share-Sheet Setup

All desktop-only crates (`seven_db_capture`, tray, global shortcuts, context menu, autostart) are isolated behind `#[cfg(desktop)]`. `seven_db_core`, `ui/`, and `upload_file_bytes` compile directly for Android.

## 1. Initialize Android Project
With Android Studio / Android SDK + NDK installed (`ANDROID_HOME` and `NDK_HOME` set):

```powershell
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
npm --prefix ui run tauri android init
```

## 2. Enable Android Share-Sheet (`ACTION_SEND`)
In `src-tauri/gen/android/app/src/main/AndroidManifest.xml`, add this `<intent-filter>` inside `<activity android:name=".MainActivity">`:

```xml
<intent-filter>
    <action android:name="android.intent.action.SEND" />
    <category android:name="android.intent.category.DEFAULT" />
    <data android:mimeType="*/*" />
</intent-filter>
```

When Android launches `MainActivity` with `Intent.ACTION_SEND`, read the `Intent.EXTRA_STREAM` content URI (or `Intent.EXTRA_TEXT`), pass the bytes/filename to the WebView via `window.dispatchEvent(new CustomEvent('android-share', { detail: { filename, mimeType, bytes } }))`, and the UI will call `invoke('upload_file_bytes', ...)` automatically.

## 3. Build APK / AAB
```powershell
npm --prefix ui run tauri android build -- --apk
```
