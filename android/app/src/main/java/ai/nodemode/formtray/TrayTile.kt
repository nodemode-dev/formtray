package ai.nodemode.formtray

import android.graphics.drawable.Icon
import android.service.quicksettings.Tile
import android.service.quicksettings.TileService

/** The Quick Settings tile: one tap opens FormTray at the Switcher. */
class TrayTile : TileService() {
    override fun onStartListening() {
        val tile = qsTile ?: return
        tile.icon = Icon.createWithResource(this, R.drawable.ic_tray)
        tile.label = getString(R.string.app_name)
        tile.subtitle = getString(R.string.tile_subtitle)
        tile.state = Tile.STATE_INACTIVE
        tile.updateTile()
    }

    override fun onClick() {
        startActivityAndCollapse(Tray.window(this, "switcher", 3))
    }
}
