package app.bishoplease

import android.net.wifi.WifiManager
import android.os.Bundle
import android.os.Environment.DIRECTORY_PICTURES
import android.view.View
import android.view.WindowManager.LayoutParams
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsCompat.Type

class MainActivity : TauriActivity() {
  /** Lets the app hear players and computers nearby. */
  private val network by lazy {
    (applicationContext.getSystemService(WIFI_SERVICE) as WifiManager).createMulticastLock("nearby")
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

  // It needs more power, so only while the app is on the screen.
  override fun onStart() {
    super.onStart()
    network.acquire()
  }

  override fun onStop() {
    network.release()
    super.onStop()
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

    /** Those the web view took for the app, not those of the person. */
    @JavascriptInterface
    fun deletePhotos() {
      getExternalFilesDir(DIRECTORY_PICTURES)?.listFiles()?.forEach { it.delete() }
    }
  }
}
