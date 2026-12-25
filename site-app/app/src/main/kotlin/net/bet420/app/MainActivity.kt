package net.bet420.app

import android.annotation.SuppressLint
import java.security.MessageDigest
import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import android.content.pm.ActivityInfo
import android.graphics.Bitmap
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.WindowInsets
import android.webkit.*
import android.widget.*

/** bet420.net অ্যাপ হিসেবে: লগইন মনে থাকে, গেম ভেতরেই চলে, নেট না থাকলে নিজের পাতা দেখায়। সাইট বদলালে অ্যাপ আপডেট লাগে না। */
class MainActivity : Activity() {
    private lateinit var root: FrameLayout
    private lateinit var web: WebView
    private lateinit var bar: ProgressBar
    private lateinit var offline: View
    private var failed = false
    private var video: View? = null
    private var videoDone: WebChromeClient.CustomViewCallback? = null
    private var lastBack = 0L

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        root = FrameLayout(this).apply { setBackgroundColor(getColor(R.color.base)) }
        // Android 15 থেকে অ্যাপ পুরো স্ক্রিনজুড়ে আঁকে; স্ট্যাটাস বার, নিচের বোতাম ও কীবোর্ডের জায়গা ছাড়া
        if (Build.VERSION.SDK_INT >= 30) root.setOnApplyWindowInsetsListener { v, insets ->
            val i = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout() or WindowInsets.Type.ime())
            if (video == null) v.setPadding(i.left, i.top, i.right, i.bottom) else v.setPadding(0, 0, 0, 0)
            WindowInsets.CONSUMED
        }
        setContentView(root)
        build()
        if (state == null || web.restoreState(state) == null) web.loadUrl(Links.HOME)
    }

    private fun build() {
        root.removeAllViews()
        web = makeWeb()
        bar = ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal).apply { visibility = View.GONE }
        offline = makeOffline()
        root.addView(web, MATCH_PARENT, MATCH_PARENT)
        root.addView(bar, FrameLayout.LayoutParams(MATCH_PARENT, dp(3), Gravity.TOP))
        root.addView(offline, MATCH_PARENT, MATCH_PARENT)
    }

    // সাইটটা নিজের; JavaScript ছাড়া চলে না। অ্যাপের কোনো অংশ পাতার কোডের কাছে খোলা হয় না, ফোনের ফাইলও পড়া যায় না।
    @SuppressLint("SetJavaScriptEnabled")
    private fun makeWeb(): WebView {
        val dev = deviceTag()
        return WebView(this).apply {
        setBackgroundColor(getColor(R.color.base))
        settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = true
            allowFileAccess = false
            allowContentAccess = false
            mediaPlaybackRequiresUserGesture = false
            mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
            userAgentString = "$userAgentString Bet420App/${BuildConfig.VERSION_CODE}" + if (dev != null) " Dev/$dev" else ""
        }
        // লাইভ ক্যাসিনো ও স্লট অন্য ঠিকানার ফ্রেমে চলে, সেখানে নিজের কুকি লাগে
        CookieManager.getInstance().setAcceptThirdPartyCookies(this, true)
        webViewClient = Pages()
        webChromeClient = Chrome()
        setDownloadListener { url, _, _, _, _ -> openOutside(Uri.parse(url)) }
        }
    }

    /** ফোনের স্থায়ী আইডির হ্যাশ (অ্যাপ ডিলিট-ইনস্টলেও এক; শুধু ফ্যাক্টরি-রিসেটে বদলায়)। অ্যাপ নামানোর বোনাস একই ফোনে একবারই দিতে। */
    @SuppressLint("HardwareIds")
    private fun deviceTag(): String? {
        val id = Settings.Secure.getString(contentResolver, Settings.Secure.ANDROID_ID)
        if (id.isNullOrBlank()) return null
        val d = MessageDigest.getInstance("SHA-256").digest(("bet420.dev\n" + id).toByteArray())
        return d.joinToString("") { "%02x".format(it) }.substring(0, 32)
    }

    private inner class Pages : WebViewClient() {
        override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
            val url = request.url
            if (Links.inside(url.scheme, url.host)) return false
            // পাতা নিজে থেকে অন্য অ্যাপ খুলতে পারে না, মানুষ চাপলে তবেই
            if (request.isForMainFrame && (request.hasGesture() || request.isRedirect)) openOutside(url)
            return true
        }
        override fun onPageStarted(view: WebView, url: String?, icon: Bitmap?) { failed = false }
        override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) {
            if (request.isForMainFrame) { failed = true; offline.visibility = View.VISIBLE }
        }
        override fun onPageFinished(view: WebView, url: String?) {
            if (!failed) offline.visibility = View.GONE
            CookieManager.getInstance().flush()
        }
        override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
            // মেমোরি কমে পাতা বন্ধ হলে অ্যাপ বন্ধ না হয়ে নতুন করে খোলে
            view.destroy()
            build()
            web.loadUrl(Links.HOME)
            return true
        }
    }

    private inner class Chrome : WebChromeClient() {
        override fun onProgressChanged(view: WebView, percent: Int) {
            bar.progress = percent
            bar.visibility = if (percent < 100) View.VISIBLE else View.GONE
        }
        override fun onShowCustomView(view: View, callback: CustomViewCallback) {
            if (video != null) { callback.onCustomViewHidden(); return }
            video = view
            videoDone = callback
            root.setPadding(0, 0, 0, 0)
            root.addView(view.apply { setBackgroundColor(Color.BLACK) }, MATCH_PARENT, MATCH_PARENT)
            requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_SENSOR
        }
        override fun onHideCustomView() = closeVideo()
    }

    private fun closeVideo() {
        root.removeView(video ?: return)
        video = null
        videoDone?.onCustomViewHidden()
        videoDone = null
        requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
        root.requestApplyInsets()
    }

    private fun openOutside(url: Uri) {
        val intent = if (url.scheme == "intent") try {
            // পাতা যেন অ্যাপের ভেতরের কিছু সরাসরি খুলতে না পারে
            Intent.parseUri(url.toString(), Intent.URI_INTENT_SCHEME).apply { component = null; selector = null }
        } catch (_: java.net.URISyntaxException) { return } else Intent(Intent.ACTION_VIEW, url)
        try {
            startActivity(intent.addCategory(Intent.CATEGORY_BROWSABLE))
        } catch (_: ActivityNotFoundException) {
            val back = intent.getStringExtra("browser_fallback_url")?.let(Uri::parse)
            if (back != null && Links.inside(back.scheme, back.host)) web.loadUrl(back.toString())
            else Toast.makeText(this, R.string.no_app, Toast.LENGTH_SHORT).show()
        } catch (_: SecurityException) { }
    }

    private fun makeOffline(): View = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        gravity = Gravity.CENTER
        setBackgroundColor(getColor(R.color.base))
        setPadding(dp(24), dp(24), dp(24), dp(24))
        isClickable = true
        visibility = View.GONE
        fun text(id: Int, size: Float) = addView(TextView(context).apply { setText(id); textSize = size; setTextColor(Color.WHITE); gravity = Gravity.CENTER; setPadding(0, 0, 0, dp(12)) }, WRAP_CONTENT, WRAP_CONTENT)
        text(R.string.offline_title, 20f)
        text(R.string.offline_text, 15f)
        addView(Button(context).apply { setText(R.string.retry); setOnClickListener { if (web.url == null) web.loadUrl(Links.HOME) else web.reload() } }, WRAP_CONTENT, WRAP_CONTENT)
    }

    @Deprecated("Deprecated in Java")
    override fun onBackPressed() {
        if (video != null) return closeVideo()
        if (web.canGoBack()) return web.goBack()
        val now = System.currentTimeMillis()
        if (now - lastBack < 2500) return finish()
        lastBack = now
        Toast.makeText(this, R.string.exit_again, Toast.LENGTH_SHORT).show()
    }

    override fun onSaveInstanceState(out: Bundle) { super.onSaveInstanceState(out); web.saveState(out) }
    override fun onResume() { super.onResume(); web.onResume() }
    override fun onPause() { web.onPause(); CookieManager.getInstance().flush(); super.onPause() }
    override fun onDestroy() { root.removeAllViews(); web.destroy(); super.onDestroy() }

    private fun dp(v: Int) = (v * resources.displayMetrics.density).toInt()
}
