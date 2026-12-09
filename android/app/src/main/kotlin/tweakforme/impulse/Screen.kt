package tweakforme.impulse

import androidx.annotation.DrawableRes
import androidx.annotation.StringRes

enum class Action(@param:StringRes val label: Int) {
    Scan(R.string.android_scan),
    Retry(R.string.android_retry),
    Settings(R.string.android_settings),
    Update(R.string.android_update),
}

/** The app's own screens, shown instead of the panel; `address` shows the remembered PC's. */
enum class Screen(
    @param:DrawableRes val icon: Int,
    @param:StringRes val title: Int,
    @param:StringRes val body: Int?,
    val primary: Action,
    val secondary: Action? = null,
    val address: Boolean = false,
) {
    Welcome(R.drawable.icon_scan, R.string.android_pair_title, R.string.android_pair_body, Action.Scan),
    Connecting(R.drawable.icon_wifi, R.string.android_connecting, null, Action.Scan, address = true),
    Unreachable(
        R.drawable.icon_wifi_off,
        R.string.android_unreachable_title,
        R.string.android_unreachable_body,
        Action.Retry,
        Action.Scan,
        address = true,
    ),
    CameraOff(R.drawable.icon_camera_off, R.string.android_camera_off_title, R.string.android_camera_off_body, Action.Settings, Action.Scan),
    NetworkOff(R.drawable.icon_wifi_off, R.string.android_network_off_title, R.string.android_network_off_body, Action.Settings, Action.Retry),
    OldWebView(R.drawable.icon_refresh, R.string.android_webview_old_title, R.string.android_webview_old_body, Action.Update),
}
