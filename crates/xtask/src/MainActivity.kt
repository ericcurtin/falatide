// SPDX-License-Identifier: Apache-2.0
package dev.dioxus.main

import android.content.res.Configuration
import android.os.Build
import android.os.Bundle
import android.os.SystemClock
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager.LayoutParams
import android.webkit.WebView
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import io.github.ericcurtin.falatide.R

typealias BuildConfig = io.github.ericcurtin.falatide.BuildConfig

class MainActivity : WryActivity() {
    private var web: WebView? = null
    private var cover: View? = null
    private var started = 0L

    override fun onCreate(savedInstanceState: Bundle?) {
        started = SystemClock.uptimeMillis()
        WindowCompat.setDecorFitsSystemWindows(window, false)
        if (Build.VERSION.SDK_INT >= 30) {
            window.attributes.layoutInDisplayCutoutMode = LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
        } else if (Build.VERSION.SDK_INT >= 28) {
            window.attributes.layoutInDisplayCutoutMode = LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
        }
        super.onCreate(savedInstanceState)
        // The page never lies under the camera, the system bars or the keyboard.
        ViewCompat.setOnApplyWindowInsetsListener(findViewById(android.R.id.content)) { view, insets ->
            val taken = WindowInsetsCompat.Type.systemBars() or
                WindowInsetsCompat.Type.displayCutout() or
                WindowInsetsCompat.Type.ime()
            val edge = insets.getInsets(taken)
            view.setPadding(edge.left, edge.top, edge.right, edge.bottom)
            WindowInsetsCompat.CONSUMED
        }
        paint()
        if (Build.VERSION.SDK_INT >= 31) {
            splashScreen.setOnExitAnimationListener { splash -> cover = splash; uncover() }
        } else {
            val plain = View(this)
            plain.setBackgroundResource(R.color.page)
            (window.decorView as ViewGroup).addView(plain, LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT)
            cover = plain
            plain.post { uncover() }
        }
    }

    override fun onWebViewCreate(webView: WebView) {
        web = webView
        webView.overScrollMode = View.OVER_SCROLL_NEVER
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        paint()
    }

    private fun paint() {
        val page = getColor(R.color.page)
        val night = resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
        window.decorView.setBackgroundColor(page)
        if (Build.VERSION.SDK_INT < 35) {
            @Suppress("DEPRECATION")
            window.statusBarColor = page
            @Suppress("DEPRECATION")
            window.navigationBarColor = page
        }
        WindowCompat.getInsetsController(window, window.decorView).apply {
            isAppearanceLightStatusBars = !night
            isAppearanceLightNavigationBars = !night
        }
    }

    /** Keeps the start picture up until the game has drawn its first screen. */
    private fun uncover() {
        val view = cover ?: return
        val again = Runnable { uncover() }
        val waited = SystemClock.uptimeMillis() - started
        val page = web
        if (waited > 8000) {
            reveal(view)
        } else if (page == null) {
            view.postDelayed(again, 30)
        } else {
            page.evaluateJavascript("!!document.querySelector('#main > *')") { drawn ->
                // The delay gives the web view time to put what is in the page on the screen.
                if (drawn == "true") view.postDelayed({ reveal(view) }, 120) else view.postDelayed(again, 30)
            }
        }
    }

    private fun reveal(view: View) {
        cover = null
        view.animate().alpha(0f).setDuration(180).withEndAction {
            if (Build.VERSION.SDK_INT >= 31 && view is android.window.SplashScreenView) {
                view.remove()
            } else {
                (view.parent as? ViewGroup)?.removeView(view)
            }
        }
    }
}
