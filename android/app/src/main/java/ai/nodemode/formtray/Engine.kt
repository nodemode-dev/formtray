package ai.nodemode.formtray

import android.content.Context
import org.json.JSONObject

object Native {
    init {
        System.loadLibrary("formtray_android")
    }

    @JvmStatic
    external fun start(home: String, key: ByteArray): String

    @JvmStatic
    external fun call(cmd: String, args: String): String
}

class EngineError(message: String) : Exception(message)

object Engine {
    private val lock = Any()
    private var outcome: Result<Unit>? = null

    fun start(context: Context): Result<Unit> = synchronized(lock) {
        outcome?.let { return it }
        val result = runCatching {
            val key = FormSecretKey.load(context, "formtray-secrets")
            val said = try {
                Native.start(context.filesDir.absolutePath, key)
            } finally {
                key.fill(0)
            }
            val answer = JSONObject(said)
            if (answer.has("error")) throw EngineError(answer.getString("error"))
        }
        if (result.isSuccess || result.exceptionOrNull() is SecretKeyError) outcome = result
        result
    }

    fun call(context: Context, cmd: String, args: JSONObject = JSONObject()): Any? {
        start(context).getOrThrow()
        val answer = JSONObject(Native.call(cmd, args.toString()))
        if (answer.has("error")) throw EngineError(answer.optString("error"))
        return answer.opt("ok")
    }

    fun raw(context: Context, cmd: String, args: String): String {
        val started = start(context)
        if (started.isFailure) return JSONObject().put("error", started.exceptionOrNull()?.message ?: "FormTray's engine did not start").toString()
        return Native.call(cmd, args)
    }
}
