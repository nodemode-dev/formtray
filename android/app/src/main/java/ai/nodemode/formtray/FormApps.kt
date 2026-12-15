package ai.nodemode.formtray

import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Canvas
import org.json.JSONArray
import org.json.JSONObject

/** The Form apps on this device: found by their Android package names, opened by their launcher entries. */
object FormApps {
    data class Shown(val id: String, val name: String, val pkg: String)

    private fun packages(context: Context): JSONObject = Engine.call(context, "packages") as? JSONObject ?: JSONObject()

    fun installed(context: Context): Map<String, String> {
        val pm = context.packageManager
        val known = packages(context)
        val found = mutableMapOf<String, String>()
        for (id in known.keys()) {
            val names = known.optJSONArray(id) ?: continue
            for (i in 0 until names.length()) {
                val pkg = names.optString(i)
                if (pkg != context.packageName && pm.getLaunchIntentForPackage(pkg) != null) {
                    found[id] = pkg
                    break
                }
            }
        }
        return found
    }

    fun outside(context: Context): JSONObject {
        val installed = installed(context)
        val running = installed.filter { (_, pkg) -> EngineProvider.sameSigner(context, pkg) && EngineProvider.query(context, pkg) != null }.keys
        return JSONObject().put("installed", JSONObject(installed)).put("running", JSONArray(running.toList()))
    }

    fun snapshot(context: Context): JSONObject = Engine.call(context, "snapshot", JSONObject().put("outside", outside(context))) as JSONObject

    fun open(context: Context, id: String): String {
        val pkg = installed(context)[id]
        val record = Engine.call(context, "open_record", JSONObject().put("id", id)) as? JSONObject
        val name = record?.optString("name").orEmpty().ifBlank { id }
        val launch = pkg?.let { context.packageManager.getLaunchIntentForPackage(it) }
            ?: throw EngineError("$name is not installed on this device.")
        context.startActivity(launch.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        return name
    }

    fun shortlist(snapshot: JSONObject, installed: Map<String, String>, limit: Int): List<Shown> {
        val order = (snapshot.optJSONObject("prefs")?.optJSONArray("pinned") ?: JSONArray()).let { list -> List(list.length()) { list.optString(it) } }
        val apps = snapshot.optJSONArray("apps") ?: JSONArray()
        val rows = List(apps.length()) { apps.getJSONObject(it) }.filter { it.optString("id") in installed && !it.optBoolean("hidden") }
        val pinned = order.mapNotNull { id -> rows.firstOrNull { it.optString("id") == id } }
        val recent = rows.filter { it.optLong("last") > 0 }.sortedByDescending { it.optLong("last") }
        return (pinned + recent + rows).distinctBy { it.optString("id") }.take(limit).map {
            val id = it.optString("id")
            Shown(id, it.optString("name").ifBlank { id }, installed.getValue(id))
        }
    }

    fun icon(context: Context, pkg: String, size: Int): Bitmap? = runCatching {
        val drawable = context.packageManager.getApplicationIcon(pkg)
        Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888).also { bitmap ->
            drawable.setBounds(0, 0, size, size)
            drawable.draw(Canvas(bitmap))
        }
    }.getOrNull()
}
