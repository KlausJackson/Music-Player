package com.musicplayer

import android.os.Bundle
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }

  /**
   * Many web view versions report `env(safe-area-inset-bottom)` as 0, which puts our tabs under
   * the gesture bar, so the page gets the real value (in CSS pixels) from here.
   */
  override fun onWebViewCreate(webView: WebView) {
    val insets = Insets()
    webView.addJavascriptInterface(insets, "AndroidInsets")
    ViewCompat.setOnApplyWindowInsetsListener(window.decorView) { view, all ->
      val px = all.getInsets(WindowInsetsCompat.Type.navigationBars()).bottom
      insets.bottom = px / resources.displayMetrics.density
      webView.evaluateJavascript("window.dispatchEvent(new Event('insets'))", null)
      ViewCompat.onApplyWindowInsets(view, all)
    }
    ViewCompat.requestApplyInsets(window.decorView)
  }

  class Insets {
    @Volatile var bottom = 0f
      @JavascriptInterface get
  }
}
