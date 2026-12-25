package org.pawbit.app;
import android.accessibilityservice.AccessibilityService;
import android.view.accessibility.AccessibilityEvent;
public final class ClickService extends AccessibilityService {
    @Override public void onAccessibilityEvent(AccessibilityEvent event) {
        if (event.getEventType() != AccessibilityEvent.TYPE_VIEW_CLICKED) return;
        CharSequence pkg = event.getPackageName();
        if (pkg != null && !getPackageName().contentEquals(pkg)) GameStore.tap(this);
    }
    @Override public void onInterrupt() {}
}
