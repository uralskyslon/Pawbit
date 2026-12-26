package org.pawbit.app;

import android.app.AlertDialog;
import android.content.Intent;
import android.net.Uri;
import android.provider.Settings;
import android.os.Handler;
import android.os.Looper;
import android.widget.Toast;
import org.json.JSONObject;
import org.json.JSONArray;
import java.net.HttpURLConnection;
import java.net.URL;
import java.io.*;
import java.security.MessageDigest;
import java.util.concurrent.atomic.AtomicBoolean;

final class Updates {
    private static final AtomicBoolean running=new AtomicBoolean();
    private static final Handler main=new Handler(Looper.getMainLooper());
    private static final String API="https://api.github.com/repos/uralskyslon/Pawbit/releases/latest";
    private static HttpURLConnection connect(String url) throws Exception {
        HttpURLConnection c=(HttpURLConnection)new URL(url).openConnection();
        c.setConnectTimeout(20000); c.setReadTimeout(60000); c.setRequestProperty("User-Agent","Pawbit-Android");
        return c;
    }
    static boolean automatic(MainActivity a) {
        return a.getSharedPreferences("updates",0).getBoolean("auto",true);
    }
    static void setAutomatic(MainActivity a,boolean enabled) {
        a.getSharedPreferences("updates",0).edit().putBoolean("auto",enabled).apply();
    }
    static void check(MainActivity a,boolean manual) {
        if(!manual && !automatic(a)) return;
        long now=System.currentTimeMillis();
        if(!manual && now-a.getSharedPreferences("updates",0).getLong("last",0)<86400000L) return;
        if(!running.compareAndSet(false,true)) return;
        new Thread(()->{
            try {
                HttpURLConnection c=connect(API);
                String json;
                try(BufferedReader r=new BufferedReader(new InputStreamReader(c.getInputStream(),java.nio.charset.StandardCharsets.UTF_8))) {
                    StringBuilder b=new StringBuilder(); String line; while((line=r.readLine())!=null) b.append(line); json=b.toString();
                } finally { c.disconnect(); }
                JSONObject release=new JSONObject(json);
                String tag=release.getString("tag_name").replaceFirst("^v","");
                String notes=release.optString("body","").trim();
                if(notes.length()>900) notes=notes.substring(0,900)+"…";
                final String releaseNotes=notes;
                a.getSharedPreferences("updates",0).edit().putLong("last",now).apply();
                if(compare(tag,BuildConfig.VERSION_NAME)<=0) {
                    if(manual) show(a,()->Toast.makeText(a,"Версия актуальна",Toast.LENGTH_SHORT).show());
                    return;
                }
                JSONArray assets=release.getJSONArray("assets"); String url=null,hash=null;
                for(int i=0;i<assets.length();i++) {
                    JSONObject asset=assets.getJSONObject(i);
                    if(!"Pawbit-Android.apk".equals(asset.optString("name"))) continue;
                    url=asset.getString("browser_download_url"); hash=asset.optString("digest");
                }
                if(url==null || !url.startsWith("https://github.com/uralskyslon/Pawbit/releases/download/") || hash==null || !hash.matches("sha256:[a-fA-F0-9]{64}"))
                    throw new IOException("Нет проверяемого APK");
                File temp=new File(a.getCacheDir(),"update-part.tmp");
                MessageDigest digest=MessageDigest.getInstance("SHA-256");
                HttpURLConnection download=connect(url);
                try(InputStream in=download.getInputStream(); OutputStream out=new FileOutputStream(temp)) {
                    byte[] buf=new byte[32768]; int n; while((n=in.read(buf))!=-1) { digest.update(buf,0,n); out.write(buf,0,n); }
                } finally { download.disconnect(); }
                StringBuilder hex=new StringBuilder(); for(byte b:digest.digest()) hex.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
                if(!hash.substring(7).equalsIgnoreCase(hex.toString())) { temp.delete(); throw new IOException("SHA-256 не совпадает"); }
                File apk=new File(a.getCacheDir(),"verified-update.apk");
                if(apk.exists() && !apk.delete()) throw new IOException("Не удалось заменить APK");
                if(!temp.renameTo(apk)) throw new IOException("Не удалось сохранить APK");
                show(a,()->new AlertDialog.Builder(a).setTitle("Обновление "+tag)
                    .setMessage("APK скачан и проверен. Android запросит подтверждение установки.\n\n"+(releaseNotes.isEmpty()?"Исправления и улучшения Pawbit.":releaseNotes))
                    .setNegativeButton("Позже",null).setPositiveButton("Установить",(d,w)->install(a)).show());
            } catch(Exception e) {
                if(manual) show(a,()->new AlertDialog.Builder(a).setTitle("Проверка обновлений").setMessage(e.getMessage()).setPositiveButton("ОК",null).show());
            } finally { running.set(false); }
        },"pawbit-updates").start();
    }
    private static int compare(String a,String b) {
        String[] x=a.split("\\."),y=b.split("\\.");
        for(int i=0;i<Math.max(x.length,y.length);i++) {
            int m=i<x.length?Integer.parseInt(x[i]):0,n=i<y.length?Integer.parseInt(y[i]):0;
            if(m!=n) return Integer.compare(m,n);
        } return 0;
    }
    private static void show(MainActivity a,Runnable r) {
        main.post(()->{if(!a.isFinishing() && !a.isDestroyed() && a.hasWindowFocus()) r.run();});
    }
    static void install(MainActivity a) {
        try {
            if(!a.getPackageManager().canRequestPackageInstalls()) {
                a.startActivity(new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,Uri.parse("package:"+a.getPackageName())));
                Toast.makeText(a,"Разрешите установку и нажмите «Установить APK» в настройках Pawbit",Toast.LENGTH_LONG).show();
                return;
            }
            Intent i=new Intent(Intent.ACTION_VIEW).setDataAndType(Uri.parse("content://org.pawbit.app.updates/apk"),"application/vnd.android.package-archive")
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
            a.startActivity(i);
        } catch(Exception e) { Toast.makeText(a,"Не удалось открыть установщик",Toast.LENGTH_LONG).show(); }
    }
    private Updates() {}
}
