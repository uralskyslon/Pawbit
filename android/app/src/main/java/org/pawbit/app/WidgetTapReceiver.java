package org.pawbit.app;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
public final class WidgetTapReceiver extends BroadcastReceiver {
    @Override public void onReceive(Context c, Intent i) {
        GameStore.tap(c);
        WidgetBase.refreshAll(c);
    }
}
