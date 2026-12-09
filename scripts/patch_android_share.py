#!/usr/bin/env python3
"""Patch generated Tauri Android project to accept ACTION_SEND share intents."""
from pathlib import Path
import re
import sys

MANIFEST = Path("src-tauri/gen/android/app/src/main/AndroidManifest.xml")
GRADLE = Path("src-tauri/gen/android/app/build.gradle.kts")
MAIN_ACTIVITY = Path("src-tauri/gen/android/app/src/main/java/pw/7db/client/MainActivity.kt")

INTENT_FILTER = """            <intent-filter>
                <action android:name="android.intent.action.SEND" />
                <category android:name="android.intent.category.DEFAULT" />
                <data android:mimeType="*/*" />
            </intent-filter>"""

KOTLIN_ACTIVITY = """package pw.7db.client

import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.os.Bundle
import android.provider.OpenableColumns
import android.util.Base64
import android.view.View
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.biometric.BiometricManager
import androidx.biometric.BiometricPrompt
import androidx.core.content.ContextCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import org.json.JSONObject

class MainActivity : TauriActivity() {
  private var webViewRef: WebView? = null
  private var pendingShareJs: String? = null

  inner class BiometricBridge {
    @JavascriptInterface
    fun isAvailable(): Boolean {
      val bm = BiometricManager.from(this@MainActivity)
      val authenticators = BiometricManager.Authenticators.BIOMETRIC_STRONG or
        BiometricManager.Authenticators.BIOMETRIC_WEAK or
        BiometricManager.Authenticators.DEVICE_CREDENTIAL
      return bm.canAuthenticate(authenticators) == BiometricManager.BIOMETRIC_SUCCESS
    }

    @JavascriptInterface
    fun authenticate() {
      runOnUiThread {
        val executor = ContextCompat.getMainExecutor(this@MainActivity)
        val callback = object : BiometricPrompt.AuthenticationCallback() {
          override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) {
            emitBiometricResult(true, null)
          }

          override fun onAuthenticationError(errorCode: Int, errString: CharSequence) {
            emitBiometricResult(false, errString.toString())
          }

          override fun onAuthenticationFailed() {
            // System UI shows retry feedback; wait for final success or error/cancel
          }
        }
        val prompt = BiometricPrompt(this@MainActivity, executor, callback)
        val info = BiometricPrompt.PromptInfo.Builder()
          .setTitle("Unlock 7DataBin")
          .setSubtitle("Authenticate to access your files")
          .setAllowedAuthenticators(
            BiometricManager.Authenticators.BIOMETRIC_STRONG or
              BiometricManager.Authenticators.BIOMETRIC_WEAK or
              BiometricManager.Authenticators.DEVICE_CREDENTIAL
          )
          .build()
        prompt.authenticate(info)
      }
    }
  }

  private fun emitBiometricResult(ok: Boolean, error: String?) {
    val json = JSONObject()
      .put("ok", ok)
      .put("error", error ?: "")
      .toString()
    val js = "window.dispatchEvent(new CustomEvent('android-biometric', { detail: $json }));"
    webViewRef?.post { webViewRef?.evaluateJavascript(js, null) }
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    // Ensure status bar, camera cutout, and bottom gesture bar never overlap the WebView
    window.decorView.setBackgroundColor(Color.parseColor("#181613"))
    val content = findViewById<View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(content) { v, insets ->
      val bars = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
      )
      v.setPadding(bars.left, bars.top, bars.right, bars.bottom)
      insets
    }
    handleShareIntent(intent)
  }

  override fun onNewIntent(intent: Intent) {
    super.onNewIntent(intent)
    setIntent(intent)
    handleShareIntent(intent)
  }

  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    webViewRef = webView
    webView.addJavascriptInterface(BiometricBridge(), "AndroidBiometric")
    pendingShareJs?.let { js ->
      webView.postDelayed({ webView.evaluateJavascript(js, null) }, 600)
      pendingShareJs = null
    }
  }

  private fun handleShareIntent(intent: Intent?) {
    if (intent?.action != Intent.ACTION_SEND) return
    val mimeType = intent.type ?: "application/octet-stream"

    val payload: Triple<String, String, ByteArray>? =
      if (mimeType.startsWith("text/") && intent.hasExtra(Intent.EXTRA_TEXT)) {
        val text = intent.getStringExtra(Intent.EXTRA_TEXT) ?: return
        Triple("shared_${System.currentTimeMillis() / 1000}.txt", "text/plain; charset=utf-8", text.toByteArray(Charsets.UTF_8))
      } else {
        @Suppress("DEPRECATION")
        val uri: Uri = intent.getParcelableExtra(Intent.EXTRA_STREAM) ?: return
        val bytes = contentResolver.openInputStream(uri)?.use { it.readBytes() } ?: return
        val name = queryDisplayName(uri) ?: "shared_${System.currentTimeMillis() / 1000}.bin"
        Triple(name, mimeType, bytes)
      }

    val (filename, mime, bytes) = payload ?: return
    val b64 = Base64.encodeToString(bytes, Base64.NO_WRAP)
    val json = JSONObject()
      .put("filename", filename)
      .put("mimeType", mime)
      .put("base64", b64)
      .toString()

    val js = \"\"\"
      (function() {
        const d = $json;
        const bin = atob(d.base64);
        const arr = new Array(bin.length);
        for (let i = 0; i < bin.length; i++) arr[i] = bin.charCodeAt(i);
        window.dispatchEvent(new CustomEvent('android-share', {
          detail: { filename: d.filename, mimeType: d.mimeType, bytes: arr }
        }));
      })();
    \"\"\".trimIndent()

    val wv = webViewRef
    if (wv != null) {
      wv.post { wv.evaluateJavascript(js, null) }
    } else {
      pendingShareJs = js
    }
  }

  private fun queryDisplayName(uri: Uri): String? {
    contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
      if (cursor.moveToFirst()) {
        val idx = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
        if (idx >= 0) return cursor.getString(idx)
      }
    }
    return null
  }
}
"""


def main() -> int:
    if not MANIFEST.is_file():
        print(f"Manifest not found at {MANIFEST}", file=sys.stderr)
        return 1

    text = MANIFEST.read_text(encoding="utf-8")
    if "android.intent.action.SEND" not in text:
        updated, count = re.subn(
            r"(</intent-filter>)",
            r"\1\n" + INTENT_FILTER,
            text,
            count=1,
        )
        if count == 0:
            print("Could not locate </intent-filter> in AndroidManifest.xml", file=sys.stderr)
            return 1
        MANIFEST.write_text(updated, encoding="utf-8")
        print("Patched AndroidManifest.xml with ACTION_SEND intent-filter")

    if GRADLE.is_file():
        gtext = GRADLE.read_text(encoding="utf-8")
        if "androidx.biometric:biometric" not in gtext:
            gtext, gcount = re.subn(
                r"(dependencies\s*\{)",
                r'\1\n    implementation("androidx.biometric:biometric:1.1.0")',
                gtext,
                count=1,
            )
            if gcount > 0:
                GRADLE.write_text(gtext, encoding="utf-8")
                print("Patched build.gradle.kts with androidx.biometric:biometric:1.1.0")

    # Find MainActivity.kt (package folder may vary slightly with underscores)
    candidates = list(Path("src-tauri/gen/android/app/src/main/java").rglob("MainActivity.kt"))
    if not candidates:
        print("MainActivity.kt not found", file=sys.stderr)
        return 1
    activity_path = candidates[0]
    existing = activity_path.read_text(encoding="utf-8")
    pkg_match = re.search(r"^package\s+([\w.]+)", existing, re.MULTILINE)
    pkg = pkg_match.group(1) if pkg_match else "pw.7db.client"
    activity_path.write_text(
        KOTLIN_ACTIVITY.replace("package pw.7db.client", f"package {pkg}", 1),
        encoding="utf-8",
    )
    print(f"Patched {activity_path} (package {pkg}) with ACTION_SEND share handler")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
