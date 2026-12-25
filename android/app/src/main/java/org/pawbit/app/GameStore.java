package org.pawbit.app;

import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Bitmap;
import android.os.Handler;
import android.os.Looper;
import android.util.LruCache;

final class GameStore {
    private static SharedPreferences prefs;
    private static final Handler handler = new Handler(Looper.getMainLooper());
    private static final LruCache<String, Bitmap> images = new LruCache<>(24);
    private static boolean refreshPending;
    static synchronized void init(Context c) {
        if (prefs != null) return;
        prefs = c.getApplicationContext().getSharedPreferences("pawbit", Context.MODE_PRIVATE);
        Core.load(prefs.getString("state", ""));
    }
    private static void save() { prefs.edit().putString("state", Core.snapshot()).apply(); }
    static synchronized void tap(Context c) {
        init(c); Core.tap(); save(); schedule(c);
    }
    static synchronized boolean select(Context c, int kind, int id) {
        init(c); boolean ok = Core.select(kind, id) != 0;
        if (ok) { save(); schedule(c); } return ok;
    }
    static synchronized int chest(Context c, boolean rare) {
        init(c); int result = Core.chest(rare ? 1 : 0, System.currentTimeMillis()/1000);
        if (result >= 0) { save(); schedule(c); } return result;
    }
    private static void schedule(Context c) {
        if (refreshPending) return;
        refreshPending = true;
        Context app = c.getApplicationContext();
        handler.postDelayed(() -> {
            synchronized (GameStore.class) { refreshPending = false; }
            WidgetBase.refreshAll(app);
        }, 500);
    }
    static synchronized Bitmap bitmap(int pose) {
        int skin = (int)Core.get(3), decor = (int)Core.get(5);
        int custom = prefs.getInt("customSkin", -1), hat = prefs.getInt("hat", -1);
        String key = skin + ":" + pose + ":" + decor + ":" + custom + ":" + hat;
        Bitmap image = images.get(key);
        if (image == null) {
            int[] pixels = Core.atelierFrame(skin, decor, custom, hat, pose);
            image = Bitmap.createBitmap(pixels, 144, 112, Bitmap.Config.ARGB_8888);
            images.put(key, image);
        }
        return image;
    }
    static synchronized void atelier(Context c, int index) {
        init(c);
        prefs.edit().putInt(index < 64 ? "customSkin" : "hat", index).apply();
        schedule(c);
    }
    static synchronized void clearCustom(int kind) {
        if (kind == 0) prefs.edit().remove("customSkin").apply();
        if (kind == 1) prefs.edit().remove("hat").apply();
    }
    static synchronized Bitmap preview(int skin) {
        String key = "preview:" + skin;
        Bitmap image = images.get(key);
        if (image == null) {
            image = Bitmap.createBitmap(Core.frame(skin, 0, 0), 144, 112, Bitmap.Config.ARGB_8888);
            images.put(key, image);
        }
        return image;
    }
    static String count(long n) {
        if (n >= 1000000000L) return (n/1000000000L) + "B";
        if (n >= 1000000L) return (n/1000000L) + "M";
        if (n >= 1000L) return (n/1000L) + "K";
        return Long.toString(n);
    }
    private GameStore() {}
}
