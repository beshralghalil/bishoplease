package app.bishoplease

import android.net.wifi.WifiManager
import android.os.Bundle
import android.view.View
import android.view.WindowManager.LayoutParams
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsCompat.Type

class MainActivity : TauriActivity() {
  private val network by lazy {
    val wifi = applicationContext.getSystemService(WIFI_SERVICE) as WifiManager
    wifi.createMulticastLock("nearby").apply { setReferenceCounted(false) }
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    // Older web views do not tell the page about the clock, the camera and the keyboard.
    ViewCompat.setOnApplyWindowInsetsListener(findViewById<View>(android.R.id.content)) { page, insets ->
      val taken = insets.getInsets(Type.systemBars() or Type.displayCutout() or Type.ime())
      page.setPadding(taken.left, taken.top, taken.right, taken.bottom)
      WindowInsetsCompat.CONSUMED
    }
  }

  override fun onWebViewCreate(webView: WebView) {
    webView.addJavascriptInterface(Screen(), "PhoneScreen")
  }

  private inner class Screen {
    /** For a chess clock or a game with another person. */
    @JavascriptInterface
    fun keepOn(isOn: Boolean) = runOnUiThread {
      if (isOn) window.addFlags(LayoutParams.FLAG_KEEP_SCREEN_ON)
      else window.clearFlags(LayoutParams.FLAG_KEEP_SCREEN_ON)
    }

    /** To find players nearby. It needs more power, so only while somebody looks. */
    @JavascriptInterface
    fun hearNetwork(isOn: Boolean) = runOnUiThread {
      if (isOn) network.acquire() else network.release()
    }
  }
}
