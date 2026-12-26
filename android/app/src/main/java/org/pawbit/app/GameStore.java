package org.pawbit.app;

import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Bitmap;
import android.os.Handler;
import android.os.Looper;
import android.util.LruCache;
import android.os.SystemClock;
import java.util.ArrayDeque;

final class GameStore {
    private static SharedPreferences prefs;
    private static final Handler handler = new Handler(Looper.getMainLooper());
    private static final LruCache<String, Bitmap> images = new LruCache<>(24);
    private static boolean refreshPending;
    private static long lastTap;
    private static int streak;
    private static final ArrayDeque<Long> recentTaps = new ArrayDeque<>();
    private static Runnable moodRefresh;
    static synchronized void init(Context c) {
        if (prefs != null) return;
        prefs = c.getApplicationContext().getSharedPreferences("pawbit", Context.MODE_PRIVATE);
        Core.load(prefs.getString("state", ""));
    }
    private static void save() { prefs.edit().putString("state", Core.snapshot()).apply(); }
    static synchronized void tap(Context c) {
        init(c);
        long now=SystemClock.elapsedRealtime();
        streak=now-lastTap<750 ? Math.min(streak+1,20) : 1;
        lastTap=now;
        recentTaps.addLast(now);
        while(!recentTaps.isEmpty() && now-recentTaps.peekFirst()>8000) recentTaps.removeFirst();
        Core.tap(); save(); schedule(c);
        Context app=c.getApplicationContext();
        if(moodRefresh!=null) handler.removeCallbacks(moodRefresh);
        moodRefresh=()->{WidgetBase.refreshAll(app); LockNotice.update(app);};
        handler.postDelayed(moodRefresh,31000);
    }
    static synchronized boolean care(Context c, int action) {
        init(c);
        if (Core.petInteract(action) == 0) return false;
        save(); schedule(c); return true;
    }
    static synchronized void changed(Context c) {init(c);save();schedule(c);}
    static synchronized boolean species(Context c,int kind) {
        init(c); if(Core.petSetKind(kind)==0) return false;
        save(); images.evictAll(); schedule(c); return true;
    }
    static synchronized long lifeAction(Context c,int action,int value) {
        init(c); long result=Core.lifeAction(action,value); save(); schedule(c); return result;
    }
    static synchronized boolean addTask(Context c,String title,boolean weekly,int reward) {
        init(c); if(Core.addTask(title,weekly?1:0,reward)==0) return false;
        save(); return true;
    }
    static synchronized String exportBackup() {
        return Core.exportBackup(prefs.getInt("customSkin",-1)+","+prefs.getInt("hat",-1));
    }
    static synchronized boolean importBackup(Context c,String data) {
        init(c);
        String old=prefs.getString("state","");
        String custom=Core.importBackup(data);
        if(custom==null) return false;
        SharedPreferences.Editor e=prefs.edit().putString("beforeImport",old)
            .remove("customSkin").remove("hat");
        try {
            String[] ids=custom.split(",");
            if(ids.length==2) {
                int skin=Integer.parseInt(ids[0]),hat=Integer.parseInt(ids[1]);
                if(skin>=0 && skin<64) e.putInt("customSkin",skin);
                if(hat>=64 && hat<128) e.putInt("hat",hat);
            }
        } catch(NumberFormatException ignored) {}
        e.putString("state",Core.snapshot()).apply();
        images.evictAll();schedule(c); return true;
    }
    static synchronized String petSummary() {
        int fullness=(int)Core.petGet(0), energy=(int)Core.petGet(1), bond=(int)Core.petGet(2);
        String species=Core.petGet(4)==1 ? "Таппи" : "Пуф";
        String[] moods={"Радуется","Доволен","Дремлет","Хочет перекусить"};
        int mood=(int)Core.petGet(5);
        return species+" · "+moods[mood>=0 && mood<moods.length?mood:0]+" · сытость "+fullness+"% · энергия "+energy+"% · привязанность "+(bond/10)+"%";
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
            LockNotice.update(app);
        }, 500);
    }
    static synchronized Bitmap bitmap(int pose) {
        int skin = (int)Core.get(3), decor = (int)Core.get(5);
        int custom = prefs.getInt("customSkin", -1), hat = prefs.getInt("hat", -1);
        int mobileSkin=Core.mobileGet(0), mobileHat=Core.mobileGet(1);
        int species=(int)Core.petGet(4);
        String key = skin + ":" + pose + ":" + decor + ":" + custom + ":" + hat+":"+mobileSkin+":"+mobileHat+":"+species;
        Bitmap image = images.get(key);
        if (image == null) {
            int[] pixels = mobileSkin>=0 ? Core.mobileFrame(mobileSkin,pose) :
                Core.atelierFrame(skin, 0, custom, -1, pose);
            if(species==1) pixels=Core.tappyFrame(pixels,pose);
            if(mobileHat<0) overlay(pixels,Core.decorLayer(decor,hat));
            if(mobileHat>=0) overlay(pixels,Core.mobileFrame(mobileHat,pose));
            image = Bitmap.createBitmap(pixels, 144, 112, Bitmap.Config.ARGB_8888);
            images.put(key, image);
        }
        return image;
    }
    static synchronized void atelier(Context c, int index) {
        init(c);
        Core.mobileClear(index<64?0:1);
        prefs.edit().putInt(index < 64 ? "customSkin" : "hat", index).apply();
        schedule(c);
    }
    static synchronized void clearCustom(int kind) {
        Core.mobileClear(kind);
        if (kind == 0) prefs.edit().remove("customSkin").apply();
        if (kind == 1) prefs.edit().remove("hat").apply();
        save();
    }
    static synchronized boolean mobileSelect(Context c,int id) {
        init(c);
        if(Core.mobileSelect(id)==0) return false;
        save(); schedule(c); return true;
    }
    static void overlay(int[] base,int[] layer) {
        for(int i=0;i<base.length;i++) if(layer[i]!=0) base[i]=layer[i];
    }
    static synchronized int moodPose() {
        long age=SystemClock.elapsedRealtime()-lastTap;
        if(lastTap==0 || age>30000) return 3;
        if(age<8000 && recentTaps.size()>=4) return 6;
        return age<1500 ? (streak%2==0?2:1) : 0;
    }
    static synchronized String mood() {
        int p=moodPose();
        return p==3?"Дремлет":p==6?"В восторге":p==1||p==2?"Радуется":"Спокоен";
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
