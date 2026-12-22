package com.monitortelefono.companion;

import android.app.PendingIntent;
import android.content.Intent;
import android.os.Build;
import android.provider.Settings;
import android.service.quicksettings.Tile;
import android.service.quicksettings.TileService;

public class MonitorTileService extends TileService {

    @Override
    public void onStartListening() {
        super.onStartListening();
        refreshTile();
    }

    @Override
    public void onClick() {
        super.onClick();
        Intent intent = new Intent(this, MainActivity.class);
        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_CLEAR_TOP);
        if (Build.VERSION.SDK_INT >= 34) {
            PendingIntent pi = PendingIntent.getActivity(
                    this,
                    50,
                    intent,
                    PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE
            );
            startActivityAndCollapse(pi);
        } else {
            openLegacy(intent);
        }
    }

    @SuppressWarnings("deprecation")
    private void openLegacy(Intent intent) {
        startActivityAndCollapse(intent);
    }

    private void refreshTile() {
        Tile tile = getQsTile();
        if (tile == null) {
            return;
        }
        String ip = MonitorForegroundService.getWifiIpv4();
        int adb = Settings.Global.getInt(getContentResolver(), Settings.Global.ADB_ENABLED, 0);

        if (!ip.isEmpty()) {
            tile.setLabel("IP " + ip);
            tile.setState(Tile.STATE_ACTIVE);
        } else {
            tile.setLabel(I18n.tr("Phone Task Manager Companion", "Phone Task Manager Companion"));
            tile.setState(adb == 1 ? Tile.STATE_ACTIVE : Tile.STATE_INACTIVE);
        }
        if (Build.VERSION.SDK_INT >= 29) {
            tile.setSubtitle(adb == 1 ? I18n.tr("ADB active · Beta 0.3.0", "ADB activo · Beta 0.3.0") : I18n.tr("Open telemetry", "Abrir telemetría"));
        }
        tile.updateTile();
    }
}
