package ai.nodemode.formtray

import android.Manifest
import android.annotation.SuppressLint
import android.content.Intent
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.graphics.Color
import android.hardware.input.InputManager
import android.net.Uri
import android.os.Bundle
import android.view.InputDevice
import android.view.View
import android.view.ViewGroup
import android.webkit.JavascriptInterface
import android.webkit.RenderProcessGoneDetail
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import android.widget.TextView
import androidx.activity.OnBackPressedCallback
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AppCompatActivity
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.webkit.ScriptHandler
import androidx.webkit.WebViewAssetLoader
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import org.json.JSONArray
import org.json.JSONObject
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit

class MainActivity : AppCompatActivity() {
    private lateinit var root: FrameLayout
    private var web: WebView? = null
    private var shown = false
    private var form = ""
    private var platform: ScriptHandler? = null
    private var page = PANEL
    private var view = ""
    private var askedTermux = false
    private val io = Executors.newFixedThreadPool(2)
    private lateinit var assets: WebViewAssetLoader

    private val notifications = registerForActivityResult(ActivityResultContracts.RequestPermission()) { Tray.refresh(this) }
    private val termux = registerForActivityResult(ActivityResultContracts.RequestPermission()) { }

    private val devices = object : InputManager.InputDeviceListener {
        override fun onInputDeviceAdded(deviceId: Int) = reform()
        override fun onInputDeviceRemoved(deviceId: Int) = reform()
        override fun onInputDeviceChanged(deviceId: Int) = reform()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        root = FrameLayout(this).apply { setBackgroundColor(Color.rgb(10, 10, 10)) }
        setContentView(root)
        ViewCompat.setOnApplyWindowInsetsListener(root) { v, insets ->
            val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout() or WindowInsetsCompat.Type.ime())
            v.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            WindowInsetsCompat.CONSUMED
        }
        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() = dismiss()
        })
        if (!WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) {
            say(getString(R.string.webview_old))
            return
        }
        assets = WebViewAssetLoader.Builder().addPathHandler("/", WebViewAssetLoader.AssetsPathHandler(this)).build()
        view = intent.getStringExtra(Tray.EXTRA_VIEW).orEmpty()
        io.execute {
            val started = Engine.start(this)
            runOnUiThread {
                started.onSuccess { open() }.onFailure { say(if (it is SecretKeyError) it.message.orEmpty() else getString(R.string.engine_failed, it.message ?: it.javaClass.simpleName)) }
            }
        }
        if (checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {
            notifications.launch(Manifest.permission.POST_NOTIFICATIONS)
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        val wanted = intent.getStringExtra(Tray.EXTRA_VIEW) ?: return
        if (web != null) show(wanted) else view = wanted
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        reform()
    }

    override fun onStart() {
        super.onStart()
        (getSystemService(INPUT_SERVICE) as InputManager).registerInputDeviceListener(devices, null)
        reform()
        if (shown) io.execute { runCatching { FormApps.snapshot(this) }.onSuccess { emit("state", it) } }
    }

    override fun onStop() {
        (getSystemService(INPUT_SERVICE) as InputManager).unregisterInputDeviceListener(devices)
        Tray.refresh(this)
        super.onStop()
    }

    override fun onDestroy() {
        web?.let {
            root.removeView(it)
            it.destroy()
        }
        web = null
        super.onDestroy()
    }

    private fun pointer(): Boolean = InputDevice.getDeviceIds().any { id ->
        InputDevice.getDevice(id)?.let { !it.isVirtual && (it.supportsSource(InputDevice.SOURCE_MOUSE) || it.supportsSource(InputDevice.SOURCE_TOUCHPAD)) } == true
    }

    private fun formFactor(): String {
        val wide = resources.configuration.screenWidthDp
        return when {
            wide >= 1024 && pointer() -> "desktop"
            wide >= 600 -> "tablet"
            else -> "phone"
        }
    }

    private fun platformScript(): String = "window.__FORM_PLATFORM__ = Object.freeze({os: \"android\", form: \"$form\"});"

    private fun reform() {
        val now = formFactor()
        if (now == form) return
        form = now
        val v = web ?: return
        platform?.remove()
        platform = WebViewCompat.addDocumentStartJavaScript(v, platformScript(), setOf(ORIGIN))
        v.evaluateJavascript("${platformScript()}document.documentElement.setAttribute('data-form', '$form');window.dispatchEvent(new CustomEvent('form-platform'));", null)
    }

    private fun say(text: String) {
        web?.let {
            root.removeView(it)
            it.destroy()
        }
        web = null
        root.removeAllViews()
        root.addView(TextView(this).apply {
            setTextColor(Color.rgb(237, 237, 237))
            textSize = 16f
            setPadding(48, 48, 48, 48)
            this.text = text
        })
    }

    @SuppressLint("SetJavaScriptEnabled")
    private fun open() {
        val v = WebView(this)
        web = v
        v.setBackgroundColor(Color.rgb(10, 10, 10))
        v.visibility = View.INVISIBLE
        v.settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = true
            allowFileAccess = false
            allowContentAccess = false
            setSupportMultipleWindows(false)
            setSupportZoom(false)
            builtInZoomControls = false
            displayZoomControls = false
            textZoom = 100
            mediaPlaybackRequiresUserGesture = true
            userAgentString = "$userAgentString FormTray-Android/${BuildConfig.VERSION_NAME}"
        }
        form = formFactor()
        platform = WebViewCompat.addDocumentStartJavaScript(v, platformScript(), setOf(ORIGIN))
        v.addJavascriptInterface(Bridge(), "FormtrayAndroid")
        v.webViewClient = object : WebViewClient() {
            override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse? = assets.shouldInterceptRequest(request.url)

            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                if (ours(request.url)) return false
                if (request.url.scheme == "https") runCatching { startActivity(Intent(Intent.ACTION_VIEW, request.url).addCategory(Intent.CATEGORY_BROWSABLE)) }
                return true
            }

            override fun onPageFinished(view: WebView, url: String?) {
                if (!ours(Uri.parse(url ?: "")) || shown) return
                shown = true
                view.visibility = View.VISIBLE
            }

            override fun onRenderProcessGone(view: WebView, detail: RenderProcessGoneDetail): Boolean {
                root.removeView(view)
                view.destroy()
                web = null
                shown = false
                recreate()
                return true
            }
        }
        root.removeAllViews()
        root.addView(v, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        load(if (view in VIEWS) "/index.html?view=$view" else "/index.html", PANEL)
    }

    private fun ours(uri: Uri): Boolean = uri.scheme == "https" && uri.host == Uri.parse(ORIGIN).host

    private fun load(path: String, kind: String) {
        page = kind
        web?.loadUrl("$ORIGIN$path")
    }

    private fun show(wanted: String) {
        when {
            wanted == "prefs" -> load("/index.html?view=prefs", PREFS)
            wanted !in VIEWS -> return
            page == PANEL -> {
                view = wanted
                emit("view:show", JSONObject().put("view", wanted).put("reason", "switch").put("moving", false))
                io.execute { runCatching { Engine.call(this, "note_view", JSONObject().put("view", wanted)) } }
            }
            else -> {
                view = wanted
                load("/index.html?view=$wanted", PANEL)
            }
        }
    }

    private fun dismiss() {
        if (page != PANEL) load(if (view in VIEWS) "/index.html?view=$view" else "/index.html", PANEL) else moveTaskToBack(true)
    }

    private fun emit(name: String, payload: Any?) {
        val body = JSONObject.quote(JSONObject().put("p", payload ?: JSONObject.NULL).toString())
        runOnUiThread { web?.evaluateJavascript("window.__formtrayAndroidEmit&&window.__formtrayAndroidEmit(${JSONObject.quote(name)},$body)", null) }
    }

    private fun answer(token: String, body: JSONObject) {
        val text = JSONObject.quote(body.toString())
        runOnUiThread { web?.evaluateJavascript("window.__formtrayAndroidDone&&window.__formtrayAndroidDone(${JSONObject.quote(token)},$text)", null) }
    }

    private fun changed(snapshot: Any?) {
        emit("state", snapshot)
        Tray.refresh(this)
    }

    private fun empty(): JSONObject = JSONObject().put("product", "formtray").put("app", "FormTray").put("appVersion", BuildConfig.VERSION_NAME).put("stamp", JSONArray(listOf(0, 0))).put("extensions", JSONArray())

    private fun handle(cmd: String, args: JSONObject): Any? = when (cmd) {
        "snapshot" -> FormApps.snapshot(this)
        "engine" -> engine(args.optString("cmd"), args.optJSONObject("args") ?: JSONObject())
        "set_prefs" -> Engine.call(this, "set_prefs", args).also { changed(it) }
        "set_hotkey" -> Engine.call(this, "set_hotkey", args)
        "open_app" -> {
            FormApps.open(this, args.optString("id"))
            changed(FormApps.snapshot(this))
            null
        }
        "quit_app" -> throw EngineError(getString(R.string.quit_refused))
        "rescan" -> {
            val snapshot = FormApps.snapshot(this)
            changed(snapshot)
            val apps = snapshot.optJSONArray("apps") ?: JSONArray()
            val found = (0 until apps.length()).count { apps.getJSONObject(it).optBoolean("installed") }
            emit("notice", resources.getQuantityString(R.plurals.rescan_found, found, found))
            null
        }
        "updates" -> {
            runCatching { FormApps.open(this, "formportal") }.getOrElse { throw EngineError(getString(R.string.portal_missing)) }
            null
        }
        "show" -> {
            val wanted = args.optString("view")
            runOnUiThread { show(wanted) }
            null
        }
        "dismiss" -> {
            runOnUiThread { dismiss() }
            null
        }
        "current_view" -> view.takeIf { it in VIEWS }
        "open_demo" -> {
            val id = args.optString("id")
            if (id !in DEMOS) throw EngineError(getString(R.string.demo_missing, id))
            runOnUiThread { load("/demos/$id.html", DEMO) }
            null
        }
        "shell_info" -> JSONObject().put("glass", "css").put("issues", JSONArray()).put("wayland", false).put("version", BuildConfig.VERSION_NAME)
        "desktop_entry_status", "desktop_entry_set" -> JSONObject().put("outcome", "none").put("appimage", false).put("enabled", false).put("path", "")
        "notices" -> runCatching { assets().open(NOTICES).bufferedReader().use { it.readText() } }.getOrElse { throw EngineError(getString(R.string.notices_missing)) }
        "extensions", "extensions_reload" -> empty()
        "extensions_stamp" -> JSONArray(listOf(0, 0))
        "extensions_manage" -> throw EngineError(getString(R.string.extensions_none))
        "settle", "app_ready", "pause_hotkeys", "extension_answer", "app_menu" -> null
        "quit_formtray" -> throw EngineError(getString(R.string.quit_self))
        else -> throw EngineError(getString(R.string.no_command, cmd))
    }

    private fun assets() = applicationContext.assets

    private fun engine(cmd: String, args: JSONObject): Any? = when (cmd) {
        "agents" -> agents(Engine.call(this, "agents") as? JSONArray ?: JSONArray())
        "agent_start" -> {
            val id = args.optString("id")
            if (Termux.AGENTS.any { it.id == id }) {
                if (!Termux.start(this, id)) throw EngineError(getString(R.string.termux_refused))
                JSONObject().put("id", id).put("done", "termux")
            } else {
                Engine.call(this, cmd, args)
            }
        }
        else -> Engine.call(this, cmd, args)
    }

    private fun agents(rows: JSONArray): JSONArray {
        if (Termux.installed(this) && !Termux.permitted(this) && !askedTermux) {
            askedTermux = true
            runOnUiThread { termux.launch(Termux.PERMISSION) }
        }
        val wait = CountDownLatch(1)
        var state: Termux.State? = null
        runOnUiThread {
            Termux.probe(this) {
                state = it
                wait.countDown()
            }
        }
        wait.await(PROBE_WAIT_S, TimeUnit.SECONDS)
        val now = state
        if (now != null && now.ready()) {
            now.found.forEach { rows.put(JSONObject().put("id", it.id).put("label", it.label).put("found", true).put("program", it.program).put("hint", "").put("how", "termux")) }
        } else {
            val why = now?.note ?: getString(R.string.termux_silent)
            val hint = (listOf(why) + Termux.STEPS.mapIndexed { i, s -> "${i + 1}. $s" }).joinToString(" ")
            rows.put(JSONObject().put("id", "termux").put("label", getString(R.string.termux_label)).put("found", false).put("program", JSONObject.NULL).put("hint", hint).put("how", "setup"))
        }
        return rows
    }

    inner class Bridge {
        @JavascriptInterface
        fun invoke(token: String, cmd: String, args: String) {
            io.execute {
                val given = runCatching { JSONObject(args) }.getOrDefault(JSONObject())
                val body = runCatching { handle(cmd, given) }.fold(
                    { JSONObject().put("ok", it ?: JSONObject.NULL) },
                    { JSONObject().put("error", it.message ?: it.javaClass.simpleName) },
                )
                answer(token, body)
            }
        }
    }

    companion object {
        private const val ORIGIN = "https://appassets.androidplatform.net"
        private const val PANEL = "panel"
        private const val PREFS = "prefs"
        private const val DEMO = "demo"
        private const val NOTICES = "THIRD-PARTY-NOTICES.txt"
        private const val PROBE_WAIT_S = 10L
        private val VIEWS = setOf("switcher", "stack", "apps", "windows", "widgets")
        private val DEMOS = setOf("overview", "switcher", "widgets")
    }
}
