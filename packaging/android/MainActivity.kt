/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 12:48:07.577606
+ Revised: 	2026/12/23 15:31:29.180916
*/

package dev.dioxus.main

import android.content.ContentValues
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.provider.MediaStore
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.addCallback
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat

typealias BuildConfig = com.breren.kartres.BuildConfig

/**
 * The app's only activity: the page fills the whole screen, under the status and navigation bars.
 *
 * The page keeps its controls clear of the bars itself, with the sizes `Bars` gives it: the web view's own
 * `env(safe-area-inset-*)` counts only the camera's cutout. Named in Dioxus.toml, because dx writes the Android
 * project again at every build.
 */
class MainActivity : WryActivity() {
    private val bars = Bars()
    private var page: WebView? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            window.isNavigationBarContrastEnforced = false
        }
        super.onCreate(savedInstanceState)
        onBackPressedDispatcher.addCallback(this) { back() }
    }

    override fun onWebViewCreate(webView: WebView) {
        page = webView
        webView.addJavascriptInterface(bars, "KartresBars")
        webView.addJavascriptInterface(Files(), "KartresFiles")
        ViewCompat.setOnApplyWindowInsetsListener(webView) { view, insets ->
            val covered = insets.getInsets(
                WindowInsetsCompat.Type.systemBars() or
                    WindowInsetsCompat.Type.displayCutout() or
                    WindowInsetsCompat.Type.ime(),
            )
            val density = view.resources.displayMetrics.density
            bars.top = covered.top / density
            bars.bottom = covered.bottom / density
            webView.evaluateJavascript("window.dispatchEvent(new Event('kartresbars'))", null)
            WindowInsetsCompat.CONSUMED
        }
    }

    /**
     * Back presses the screen's own way back, the element marked `data-back`. Without one the app goes to the
     * background, never to its end: the Rust side can't survive the activity being destroyed.
     */
    private fun back() {
        val press = "(() => { const b = document.querySelector('[data-back]'); b?.click(); return !!b; })()"
        val shown = page ?: return
        shown.evaluateJavascript(press) { pressed -> if (pressed != "true") moveTaskToBack(true) }
    }

    /** What the page can ask of the bars. The page calls it on a thread of the web view's own. */
    inner class Bars {
        @Volatile var top = 0f

        @Volatile var bottom = 0f

        /** The height the status bar covers, in CSS pixels. */
        @JavascriptInterface
        fun top(): Float = top

        /** The height the navigation bar or the keyboard covers, in CSS pixels. */
        @JavascriptInterface
        fun bottom(): Float = bottom

        /** Draws the bars' icons dark, for a light page, or light. */
        @JavascriptInterface
        fun icons(dark: Boolean) {
            runOnUiThread {
                WindowCompat.getInsetsController(window, window.decorView).apply {
                    isAppearanceLightStatusBars = dark
                    isAppearanceLightNavigationBars = dark
                }
            }
        }
    }

    /** Files for the person to keep. */
    inner class Files {
        /** Saves `text` as `name` in Downloads; answers whether it could. */
        @JavascriptInterface
        fun save(name: String, text: String): Boolean = runCatching {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                val about = ContentValues().apply { put(MediaStore.Downloads.DISPLAY_NAME, name) }
                val place = contentResolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, about)!!
                contentResolver.openOutputStream(place)!!.use { it.write(text.toByteArray()) }
            } else {
                // older phones let an app write only in its own folder without asking
                getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS)!!.resolve(name).writeText(text)
            }
        }.isSuccess
    }
}
