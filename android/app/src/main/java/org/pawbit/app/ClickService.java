package org.pawbit.app;

import android.accessibilityservice.AccessibilityService;
import android.accessibilityservice.AccessibilityServiceInfo;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.KeyEvent;
import android.view.accessibility.AccessibilityEvent;

/** Counts only events explicitly delivered by Android. Never reads event text. */
public final class ClickService extends AccessibilityService {
    private final Handler handler=new Handler(Looper.getMainLooper());
    private long lastEvent;
    private int lastType;
    private final Runnable scroll=()->GameStore.tap(this);
    private final BroadcastReceiver screen=new BroadcastReceiver() {
        @Override public void onReceive(Context c,Intent i) {
            if(Intent.ACTION_SCREEN_OFF.equals(i.getAction())) GameStore.tap(c);
        }
    };
    private boolean registered;
    @Override protected void onServiceConnected() {
        AccessibilityServiceInfo info=getServiceInfo();
        if(info!=null) {
            info.flags |= AccessibilityServiceInfo.FLAG_REQUEST_FILTER_KEY_EVENTS;
            setServiceInfo(info);
        }
        if(!registered) {
            registerReceiver(screen,new IntentFilter(Intent.ACTION_SCREEN_OFF),Context.RECEIVER_NOT_EXPORTED);
            registered=true;
        }
    }
    @Override public void onAccessibilityEvent(AccessibilityEvent e) {
        CharSequence pkg=e.getPackageName();
        if(pkg!=null && getPackageName().contentEquals(pkg)) return;
        int type=e.getEventType();
        if(type==AccessibilityEvent.TYPE_VIEW_SCROLLED) {
            handler.removeCallbacks(scroll);
            handler.postDelayed(scroll,350);
        } else if(type==AccessibilityEvent.TYPE_VIEW_CLICKED || type==AccessibilityEvent.TYPE_VIEW_TEXT_CHANGED) {
            long now=SystemClock.elapsedRealtime();
            // Some controls emit both a click and a text-change for one action.
            if(type!=lastType && now-lastEvent<80) {lastType=0; lastEvent=0; return;}
            lastType=type; lastEvent=now;
            GameStore.tap(this);
        }
    }
    @Override protected boolean onKeyEvent(KeyEvent e) {
        int key=e.getKeyCode();
        if(e.getAction()==KeyEvent.ACTION_DOWN && e.getRepeatCount()==0 &&
            (key==KeyEvent.KEYCODE_VOLUME_UP || key==KeyEvent.KEYCODE_VOLUME_DOWN || key==KeyEvent.KEYCODE_VOLUME_MUTE))
            GameStore.tap(this);
        return false;
    }
    @Override public void onInterrupt() {}
    @Override public void onDestroy() {
        handler.removeCallbacksAndMessages(null);
        if(registered) {unregisterReceiver(screen); registered=false;}
        super.onDestroy();
    }
}
