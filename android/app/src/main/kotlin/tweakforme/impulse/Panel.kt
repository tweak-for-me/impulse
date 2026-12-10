package tweakforme.impulse

import android.annotation.SuppressLint
import android.content.ActivityNotFoundException
import android.content.Intent
import android.view.ViewGroup
import android.webkit.RenderProcessGoneDetail
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.webkit.WebViewCompat

/** The PC's panel: one origin, the bridge its page alone gets, and how its loads end. */
// The panel is a script app on the PC's origin alone; the activity makes a Panel only once the WebView has the listener.
@SuppressLint("SetJavaScriptEnabled", "RequiresFeature")
class Panel(private val web: WebView, private val events: Events) {
    interface Events {
        fun asked(ask: Ask)

        /** The page drew its first frame. */
        fun shown()

        fun unreachable()

        /** The renderer died and took this WebView with it. */
        fun gone()
    }

    private enum class Load { Pending, Shown, Failed }

    private var origin: String? = null

    // The origin's page. A failed load still commits Chromium's error page: `Failed` keeps it from counting.
    private var load = Load.Pending

    init {
        web.settings.apply {
            javaScriptEnabled = true
            allowFileAccess = false
            allowContentAccess = false
            // The PC names the device by it: this app, not a browser.
            userAgentString = "$userAgentString ImpulseApp"
        }
        web.webViewClient = Client()
    }

    /** Loads the origin's page; a new code for its loaded page changes only the fragment, so the page pairs in place. */
    fun open(origin: String, code: String?) {
        val url = code?.let { "$origin/#$it" } ?: "$origin/"
        if (origin == this.origin && load == Load.Shown && code != null) {
            web.loadUrl(url)
            return events.shown()
        }
        if (origin != this.origin) {
            if (this.origin != null) WebViewCompat.removeWebMessageListener(web, BRIDGE)
            WebViewCompat.addWebMessageListener(web, BRIDGE, setOf(origin)) { _, message, _, mainFrame, _ ->
                if (mainFrame) message.data?.let(Ask::parse)?.let(events::asked)
            }
            this.origin = origin
        }
        load = Load.Pending
        web.loadUrl(url)
    }

    /** The page spends Back on its top dialog; `closed(false)` when it has none, or is not the panel yet. */
    fun closeTop(closed: (Boolean) -> Unit) = web.evaluateJavascript(CLOSE_TOP) { closed(it == "true") }

    fun pause() = web.onPause()

    fun resume() = web.onResume()

    fun destroy() = web.destroy()

    private inner class Client : WebViewClient() {
        override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
            val url = request.url
            if ("${url.scheme}://${url.authority}" == origin) return false
            try {
                view.context.startActivity(Intent(Intent.ACTION_VIEW, url))
            } catch (_: ActivityNotFoundException) {
            }
            return true
        }

        override fun onPageCommitVisible(view: WebView, url: String) {
            if (load == Load.Failed) return
            load = Load.Shown
            events.shown()
        }

        override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) = fail(request)

        // Not the panel either: a server without it answers 503.
        override fun onReceivedHttpError(view: WebView, request: WebResourceRequest, response: WebResourceResponse) = fail(request)

        private fun fail(request: WebResourceRequest) {
            if (!request.isForMainFrame) return
            load = Load.Failed
            events.unreachable()
        }

        override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
            (view.parent as? ViewGroup)?.removeView(view)
            view.destroy()
            events.gone()
            return true
        }
    }

    private companion object {
        const val BRIDGE = "impulseShell"
        // `web/panel/src/shared/shell.ts` sets it.
        const val CLOSE_TOP = "typeof impulseBack === 'function' && impulseBack() === true"
    }
}
