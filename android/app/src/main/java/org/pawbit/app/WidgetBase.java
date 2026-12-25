package org.pawbit.app;

import android.app.PendingIntent;
import android.appwidget.AppWidgetManager;
import android.appwidget.AppWidgetProvider;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.net.Uri;
import android.widget.RemoteViews;

abstract class WidgetBase extends AppWidgetProvider {
    static void update(Context c, AppWidgetManager manager, int id, boolean large) {
        GameStore.init(c);
        RemoteViews v = new RemoteViews(c.getPackageName(), large ? R.layout.widget_large : R.layout.widget_small);
        v.setImageViewBitmap(R.id.puff, GameStore.bitmap(GameStore.moodPose()));
        v.setTextViewText(R.id.count, GameStore.count(Core.get(1)));
        Intent tap = new Intent(c, WidgetTapReceiver.class).setData(Uri.parse("pawbit://widget/" + id));
        PendingIntent click = PendingIntent.getBroadcast(c, id, tap, PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
        v.setOnClickPendingIntent(R.id.widget_root, click);
        if (large) {
            v.setOnClickPendingIntent(R.id.puff, click);
            Intent open = new Intent(c, MainActivity.class).setAction(Intent.ACTION_MAIN);
            PendingIntent launch = PendingIntent.getActivity(c, id, open, PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
            v.setOnClickPendingIntent(R.id.open_app, launch);
        }
        manager.updateAppWidget(id, v);
    }
    @Override public void onUpdate(Context c, AppWidgetManager m, int[] ids) {
        for (int id : ids) update(c, m, id, !(this instanceof SmallWidget));
    }
    static void refreshAll(Context c) {
        AppWidgetManager m = AppWidgetManager.getInstance(c);
        for (int id : m.getAppWidgetIds(new ComponentName(c, SmallWidget.class))) update(c, m, id, false);
        for (int id : m.getAppWidgetIds(new ComponentName(c, LargeWidget.class))) update(c, m, id, true);
        for (int id : m.getAppWidgetIds(new ComponentName(c, LockWidget.class))) update(c, m, id, true);
    }
}
