package org.pawbit.app;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.widget.RemoteViews;

/** Optional lock-screen notification for devices without a keyguard widget host. */
final class LockNotice {
    private static final String CHANNEL="puff_lock";
    private static final int ID=418;
    static boolean enabled(Context c) {return c.getSharedPreferences("lock",0).getBoolean("enabled",false);}
    static void enable(Context c,boolean on) {
        c.getSharedPreferences("lock",0).edit().putBoolean("enabled",on).apply();
        if(on) update(c);
        else c.getSystemService(NotificationManager.class).cancel(ID);
    }
    static void update(Context c) {
        if(!enabled(c) || c.checkSelfPermission(android.Manifest.permission.POST_NOTIFICATIONS)!=PackageManager.PERMISSION_GRANTED) return;
        NotificationManager nm=c.getSystemService(NotificationManager.class);
        NotificationChannel channel=new NotificationChannel(CHANNEL,"Пуф на экране блокировки",NotificationManager.IMPORTANCE_LOW);
        channel.setLockscreenVisibility(Notification.VISIBILITY_PUBLIC);
        nm.createNotificationChannel(channel);
        RemoteViews v=new RemoteViews(c.getPackageName(),R.layout.notice_puff);
        v.setImageViewBitmap(R.id.puff,GameStore.bitmap(GameStore.moodPose()));
        v.setTextViewText(R.id.count,GameStore.count(Core.get(1)));
        Intent tap=new Intent(c,WidgetTapReceiver.class).setData(Uri.parse("pawbit://notice/tap"));
        PendingIntent click=PendingIntent.getBroadcast(c,418,tap,PendingIntent.FLAG_UPDATE_CURRENT|PendingIntent.FLAG_IMMUTABLE);
        v.setOnClickPendingIntent(R.id.puff,click);
        PendingIntent open=PendingIntent.getActivity(c,419,new Intent(c,MainActivity.class),PendingIntent.FLAG_UPDATE_CURRENT|PendingIntent.FLAG_IMMUTABLE);
        Notification n=new Notification.Builder(c,CHANNEL).setSmallIcon(R.drawable.ic_notice)
            .setContentTitle("Pawbit").setContentText("Пуф").setCustomContentView(v)
            .setCustomBigContentView(v).setContentIntent(open).setVisibility(Notification.VISIBILITY_PUBLIC)
            .setOnlyAlertOnce(true).setOngoing(true).setShowWhen(false).build();
        nm.notify(ID,n);
    }
    private LockNotice() {}
}
