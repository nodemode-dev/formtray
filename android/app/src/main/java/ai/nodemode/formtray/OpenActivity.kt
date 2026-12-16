package ai.nodemode.formtray

import android.app.Activity
import android.os.Bundle
import android.widget.Toast

/** Opens one Form app from the notification or the widget, counts it as used, and closes at once. */
class OpenActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val id = intent.getStringExtra(Tray.EXTRA_APP)
        if (id != null) {
            val opened = runCatching { FormApps.open(this, id) }
            opened.exceptionOrNull()?.let { Toast.makeText(this, it.message ?: getString(R.string.open_failed), Toast.LENGTH_LONG).show() }
            Tray.refresh(this)
        }
        finish()
    }
}
