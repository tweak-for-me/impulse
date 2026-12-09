---
paths:
  - "android/**"
  - ".github/workflows/android.yml"
---

# android

The Android app (`tweakforme.impulse`): a WebView on the remote panel the PC serves, plus what plain HTTP cannot do, a QR scanner, the screen kept on during a run, haptics. Kotlin on Views, one activity, no Compose; Gradle with a version catalog, AGP's built-in Kotlin.

## Surface
- `MainActivity`: the app's screens (`Screen`: welcome, connecting, unreachable, camera or local network refused, old WebView) and the panel, the remembered PC (its origin only, never a code), the permissions, Back, the system bars.
- `Panel`: the WebView on that origin. The bridge object `impulseShell` reaches that origin alone (`addWebMessageListener`, never `addJavascriptInterface`); a main-frame error or HTTP error (a server without the panel answers 503) is `unreachable`, a dead renderer recreates the activity.
- `Ask`: what the page posts (`web/panel/src/shared/shell.ts`): `scan`, `awake on|off`, `bars #rrggbb`. Back asks the page first (`impulseBack()`, the kit's `dismissTop`).
- `Pairing`: the scanned text, remote data; only `http://<private IPv4>:<port>/#<32 hex>` passes (`PairingTest`). A new code for the shown origin changes only the fragment: the page pairs in place.
- `Scanner`: zxing's capture activity with its prompt above the navigation bar.

## Rules
- The page pairs itself and keeps the cookie; the app never sees or logs a code or the cookie. `CookieManager.flush()` on pause.
- One origin: other links open in the browser, the bridge is set again when the origin changes.
- Texts are `android-*` ids in `locales/en.ftl`; `res/values*/strings.xml` is made from them (`IMPULSE_BLESS=1 cargo test -p checks android`, `scripts\check.ps1` first) and committed, so the build needs no Rust. Plain text only; a language gets a file only for what differs from English. `checks` matches `R.string.android_*` and `@string/android_*` to English; lint (warnings are errors) finds literal captions.
- Colors are the panel's default dark look (`res/values/app.xml`); the root's padding keeps everything off the system bars and its fill paints them, the page's bar face once it says.
- minSdk 26; WebView 111 or later (Tailwind 4), else the update screen. targetSdk 37: on Android 17 `ACCESS_LOCAL_NETWORK` is asked before a scan or a load, so a scanned code never waits on a prompt (an activity remade meanwhile would lose it).
- `.kt` files stay under 500 lines (`checks`).

## Release
- `.github/workflows/android.yml`: unit tests and lint on pull requests touching `android/`; an `android-v1.2.3` tag builds the signed APK (versionName 1.2.3, versionCode 1002003; each part under 1000, else the build stops) onto a release that is not latest, which Obtainium follows by the tag.
- The keystore comes from the secrets `ANDROID_KEYSTORE` (base64), `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`; it is made once and kept: another one cannot update an installed APK.

## Traps
- JDK 17+ for Gradle 9; a local build sets `JAVA_HOME` per process if the user's points at an older one. `ANDROID_HOME` names the SDK; no `local.properties` is kept.
- zxing-android-embedded predates edge to edge: the scan launches our `Scanner`, never its `CaptureActivity`.
- `onPageCommitVisible` follows a failed load too (Chromium's error page): `Panel` drops it.
- The emulator's Android 17 image drew WebView pages without text (2026-12); the Android 16 one does not.
