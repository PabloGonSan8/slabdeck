package dev.slabdeck.tablet;

import android.app.admin.DeviceAdminReceiver;

/** Device-admin hook. Made device owner by setup.ps1 so the app can pin itself (kiosk mode). */
public class DeckAdmin extends DeviceAdminReceiver {
}
