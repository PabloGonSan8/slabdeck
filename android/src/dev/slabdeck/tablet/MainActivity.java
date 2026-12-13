package dev.slabdeck.tablet;

import android.app.Activity;
import android.app.ActivityManager;
import android.app.admin.DevicePolicyManager;
import android.content.ComponentName;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.content.pm.ResolveInfo;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.view.View;
import android.view.WindowManager;
import android.webkit.JavascriptInterface;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import java.util.Locale;

/**
 * Fullscreen app that shows the deck UI served by the PC through `adb reverse`. A normal app by default;
 * on a dedicated tablet setup.ps1 also makes it the home screen (the `.Home` alias) and, as device owner, a kiosk.
 * The UI itself lives in web/index.html (served by the Rust app), so changing the deck never needs a new APK.
 */
public class MainActivity extends Activity {
    private static final String URL = "http://127.0.0.1:8765/";
    private static final int RETRY_MS = 3000;
    private static final int BG = 0xFF07090C; // same as the UI background, so retries don't flash
    // Shown while the PC is away. Self-contained (no network), so it can never fail and loop on itself.
    // The only text not served by the PC, so it follows the tablet's language instead of deck.json.
    private static final String WAITING = "es".equals(Locale.getDefault().getLanguage()) ? "Esperando al PC\u2026" : "Waiting for the PC\u2026";
    private static final String OFFLINE = "<!DOCTYPE html><html><head><meta charset='utf-8'>"
            + "<meta name='viewport' content='width=device-width,initial-scale=1'><style>"
            + "html,body{margin:0;height:100%;background:#07090C;color:#C9D1D9;"
            + "font:500 28px/1.2 system-ui,sans-serif;display:flex;align-items:center;justify-content:center}"
            + "p{animation:p 2.4s ease-in-out infinite}"
            + "@keyframes p{0%,100%{opacity:.35}50%{opacity:.9}}"
            + "</style></head><body><p>" + WAITING + "</p></body></html>";

    private final Handler handler = new Handler();
    private final Runnable retry = this::load;
    private WebView web;
    private volatile int seenNote = -1; // written from the JS bridge thread

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);

        // chrome://inspect over USB: profile/debug the deck UI on the tablet itself (needs adb, so USB only)
        WebView.setWebContentsDebuggingEnabled(true);
        createWeb();
    }

    /**
     * Builds a fresh WebView and loads the deck. Also called on every return from screen-off: the reference
     * tablet's WebView (Chrome 79) sometimes never draws again after a long screen-off, even though the page
     * keeps running (taps work, the display shows the last frame from before). A new WebView always draws.
     * ponytail: a full reload per wake (~1 s, localhost); keep the old one if a newer WebView proves it unneeded.
     */
    private void createWeb() {
        WebView old = web;
        handler.removeCallbacks(retry);
        web = new WebView(this);
        web.setBackgroundColor(BG);
        web.setOverScrollMode(View.OVER_SCROLL_NEVER);
        web.addJavascriptInterface(new Bridge(), "Deck");
        WebSettings s = web.getSettings();
        s.setJavaScriptEnabled(true);
        s.setMediaPlaybackRequiresUserGesture(false); // notification beep without a first tap
        s.setCacheMode(WebSettings.LOAD_NO_CACHE);
        web.setWebViewClient(new WebViewClient() {
            @SuppressWarnings("deprecation") // the old signature is the one called for main-frame errors on every API level
            @Override
            public void onReceivedError(WebView view, int code, String desc, String url) {
                // PC not plugged in or server not running yet: offline page, try the real URL again shortly.
                if (!URL.equals(url)) return; // only the deck itself; never react to the offline page
                view.loadDataWithBaseURL(null, OFFLINE, "text/html", "utf-8", null);
                handler.removeCallbacks(retry); // one pending retry at most
                handler.postDelayed(retry, RETRY_MS);
            }
        });
        setContentView(web);
        hideBars();
        if (old != null) old.destroy();
        load();
    }

    private void load() {
        web.loadUrl(URL);
    }

    @Override
    protected void onRestart() {
        super.onRestart(); // back from stopped = the screen was off (or another app was on top)
        createWeb();
    }

    @Override
    protected void onPause() {
        super.onPause();
        web.onPause(); // stop drawing into a surface that is about to go away
        // No polling while hidden: a page that read an alert now would "show" it to a dark screen, and the
        // page rebuilt on wake would then skip it as already seen.
        web.pauseTimers();
    }

    @Override
    protected void onResume() {
        super.onResume();
        web.resumeTimers(); // process-wide, so it also wakes the timers of a WebView made by createWeb
        web.onResume();
        enterKioskIfOwner();
        if (Build.VERSION.SDK_INT >= 19) web.evaluateJavascript("window.onWake&&onWake()", null);
    }

    /** JS bridge: the UI calls Deck.sleep() after 60 s without the PC, so the tablet sleeps on its own. */
    private class Bridge {
        /** Last alert id the page has shown; kept here so a rebuilt WebView still shows alerts from screen-off. */
        @JavascriptInterface
        public int seenNote() {
            return seenNote;
        }

        @JavascriptInterface
        public void seeNote(int id) {
            seenNote = id;
        }

        @JavascriptInterface
        public void sleep() {
            try {
                DevicePolicyManager dpm = (DevicePolicyManager) getSystemService(DEVICE_POLICY_SERVICE);
                if (dpm != null) dpm.lockNow();
            } catch (Exception ignored) {
                // not admin / no force-lock policy: stay awake rather than crash
            }
        }
    }

    /**
     * Kiosk mode: no status bar, no home/recents, no lock screen. Only possible as device owner
     * (setup.ps1 runs `dpm set-device-owner`); otherwise the app simply runs as a normal home screen.
     */
    private void enterKioskIfOwner() {
        if (Build.VERSION.SDK_INT < 23) return; // keyguard/status-bar/lock-task-state APIs are Android 6+
        DevicePolicyManager dpm = (DevicePolicyManager) getSystemService(DEVICE_POLICY_SERVICE);
        if (dpm == null || !dpm.isDeviceOwnerApp(getPackageName())) return;
        ComponentName admin = new ComponentName(this, DeckAdmin.class);
        dpm.setLockTaskPackages(admin, new String[] {getPackageName()});
        dpm.setKeyguardDisabled(admin, true);
        dpm.setStatusBarDisabled(admin, true);
        ActivityManager am = (ActivityManager) getSystemService(ACTIVITY_SERVICE);
        if (am != null && am.getLockTaskModeState() == ActivityManager.LOCK_TASK_MODE_NONE) {
            startLockTask();
        }
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) hideBars();
    }

    /** Full screen. Also after createWeb: the flags live on the view, so a new WebView starts without them. */
    private void hideBars() {
        web.setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                | View.SYSTEM_UI_FLAG_FULLSCREEN
                | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
    }

    @Override
    public void onBackPressed() {
        // As the home screen there is nothing to go back to; as a normal app, Back leaves it.
        if (!isHome()) super.onBackPressed();
    }

    /** True when the deck is the default launcher (dedicated tablet, setup.ps1), false when it is just an app. */
    private boolean isHome() {
        Intent home = new Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_HOME);
        ResolveInfo r = getPackageManager().resolveActivity(home, PackageManager.MATCH_DEFAULT_ONLY);
        return r != null && getPackageName().equals(r.activityInfo.packageName);
    }
}
