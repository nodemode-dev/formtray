package ai.nodemode.formtray

import android.app.Application

class FormtrayApp : Application() {
    override fun onCreate() {
        super.onCreate()
        Tray.channel(this)
        Tray.refresh(this)
    }
}
