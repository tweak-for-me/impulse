package tweakforme.impulse

import android.Manifest
import android.content.ActivityNotFoundException
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.webkit.CookieManager
import android.webkit.WebView
import android.widget.Button
import android.widget.ImageView
import android.widget.TextView
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.activity.SystemBarStyle
import androidx.activity.addCallback
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts.RequestPermission
import androidx.core.content.edit
import androidx.core.graphics.ColorUtils
import androidx.core.net.toUri
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.isVisible
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import com.google.zxing.client.android.Intents
import com.journeyapps.barcodescanner.ScanContract
import com.journeyapps.barcodescanner.ScanIntentResult
import com.journeyapps.barcodescanner.ScanOptions

class MainActivity : ComponentActivity(), Panel.Events {
    private val root by lazy { findViewById<View>(R.id.root) }
    private val page by lazy { findViewById<ViewGroup>(R.id.page) }
    private val status by lazy { findViewById<View>(R.id.status) }
    private val prefs by lazy { getSharedPreferences("host", MODE_PRIVATE) }

    // The PC's origin; a code is spent once it pairs, so it is never kept.
    private var host: String?
        get() = prefs.getString(ORIGIN, null)
        set(origin) = prefs.edit { putString(ORIGIN, origin) }

    private var panel: Panel? = null
    private var pageBars = 0

    // What waits for the local network prompt: a scan or a load, never a code.
    private var granted: () -> Unit = {}

    private val scanner = registerForActivityResult(ScanContract(), ::scanned)
    private val network = registerForActivityResult(RequestPermission()) { yes ->
        if (yes) granted() else show(Screen.NetworkOff)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge(SystemBarStyle.dark(Color.TRANSPARENT), SystemBarStyle.dark(Color.TRANSPARENT))
        super.onCreate(savedInstanceState)
        setContentView(R.layout.main)
        pageBars = getColor(R.color.bar)
        ViewCompat.setOnApplyWindowInsetsListener(root) { view, insets ->
            val types = WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime()
            val bars = insets.getInsets(types)
            view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            WindowInsetsCompat.CONSUMED
        }
        onBackPressedDispatcher.addCallback(this) {
            val panel = panel?.takeIf { page.isVisible } ?: return@addCallback leave()
            panel.closeTop { closed -> if (!closed) leave() }
        }
        when {
            !webViewFits() -> show(Screen.OldWebView)
            host == null -> show(Screen.Welcome)
            else -> open()
        }
    }

    override fun onResume() {
        super.onResume()
        panel?.resume()
    }

    override fun onPause() {
        super.onPause()
        panel?.pause()
        // The pairing cookie is written lazily.
        CookieManager.getInstance().flush()
    }

    override fun onDestroy() {
        panel?.destroy()
        super.onDestroy()
    }

    override fun asked(ask: Ask) {
        when (ask) {
            Ask.Scan -> scan()
            is Ask.Awake -> awake(ask.on)
            is Ask.Bars -> {
                pageBars = ask.color
                if (page.isVisible) paintBars(ask.color)
            }
        }
    }

    override fun shown() {
        status.isVisible = false
        page.isVisible = true
        paintBars(pageBars)
    }

    override fun unreachable() = show(Screen.Unreachable)

    override fun gone() {
        panel = null
        recreate()
    }

    private fun open() = withNetwork { load(null) }

    /** A code comes from a scan, which asked for the network before it. */
    private fun load(code: String?) {
        val origin = host ?: return show(Screen.Welcome)
        val panel = panel ?: Panel(WebView(this).also(page::addView), this).also { panel = it }
        panel.open(origin, code)
        if (!page.isVisible) show(Screen.Connecting)
    }

    /** Android 17 asks before the app reaches a LAN address. */
    private fun withNetwork(then: () -> Unit) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.CINNAMON_BUN ||
            checkSelfPermission(Manifest.permission.ACCESS_LOCAL_NETWORK) == PackageManager.PERMISSION_GRANTED
        ) {
            return then()
        }
        granted = then
        network.launch(Manifest.permission.ACCESS_LOCAL_NETWORK)
    }

    private fun show(screen: Screen) {
        awake(false)
        paintBars(getColor(R.color.bar))
        page.isVisible = false
        status.isVisible = true
        findViewById<ImageView>(R.id.icon).setImageResource(screen.icon)
        findViewById<TextView>(R.id.title).setText(screen.title)
        findViewById<TextView>(R.id.body).apply {
            isVisible = screen.body != null
            screen.body?.let(::setText)
        }
        findViewById<TextView>(R.id.address).apply {
            isVisible = screen.address
            text = host?.removePrefix("http://")
        }
        bind(findViewById(R.id.primary), screen.primary)
        bind(findViewById(R.id.secondary), screen.secondary)
    }

    private fun bind(button: Button, action: Action?) {
        button.isVisible = action != null
        action ?: return
        button.setText(action.label)
        button.setOnClickListener { act(action) }
    }

    private fun act(action: Action) = when (action) {
        Action.Scan -> scan()
        Action.Retry -> open()
        Action.Settings -> startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null)))
        Action.Update -> update()
    }

    private fun scan() = withNetwork {
        scanner.launch(
            ScanOptions()
                .setDesiredBarcodeFormats(ScanOptions.QR_CODE)
                .setPrompt(getString(R.string.android_scan_prompt))
                .setBeepEnabled(false)
                .setOrientationLocked(false)
                .setCaptureActivity(Scanner::class.java)
                .addExtra(Intents.Scan.SHOW_MISSING_CAMERA_PERMISSION_DIALOG, false),
        )
    }

    private fun scanned(result: ScanIntentResult) {
        val text = result.contents
        val pairing = text?.let(Pairing::parse)
        when {
            pairing != null -> {
                host = pairing.origin
                load(pairing.code)
            }
            text != null -> Toast.makeText(this, R.string.android_scan_wrong, Toast.LENGTH_LONG).show()
            result.originalIntent?.hasExtra(Intents.Scan.MISSING_CAMERA_PERMISSION) == true -> show(Screen.CameraOff)
        }
    }

    private fun awake(on: Boolean) {
        val flag = WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON
        if (on) window.addFlags(flag) else window.clearFlags(flag)
    }

    private fun paintBars(color: Int) {
        root.setBackgroundColor(color)
        val light = ColorUtils.calculateLuminance(color) > 0.5
        WindowCompat.getInsetsController(window, root).apply {
            isAppearanceLightStatusBars = light
            isAppearanceLightNavigationBars = light
        }
    }

    // Tailwind 4 needs Chrome 111; the bridge needs the message listener.
    private fun webViewFits(): Boolean {
        val major = WebViewCompat.getCurrentWebViewPackage(this)?.versionName?.substringBefore('.')?.toIntOrNull() ?: return false
        return major >= WEBVIEW_FLOOR && WebViewFeature.isFeatureSupported(WebViewFeature.WEB_MESSAGE_LISTENER)
    }

    private fun update() {
        val id = WebViewCompat.getCurrentWebViewPackage(this)?.packageName ?: "com.google.android.webview"
        try {
            startActivity(Intent(Intent.ACTION_VIEW, "market://details?id=$id".toUri()))
        } catch (_: ActivityNotFoundException) {
            startActivity(Intent(Intent.ACTION_VIEW, "https://play.google.com/store/apps/details?id=$id".toUri()))
        }
    }

    private fun OnBackPressedCallback.leave() {
        isEnabled = false
        onBackPressedDispatcher.onBackPressed()
        isEnabled = true
    }

    private companion object {
        const val ORIGIN = "origin"
        const val WEBVIEW_FLOOR = 111
    }
}
