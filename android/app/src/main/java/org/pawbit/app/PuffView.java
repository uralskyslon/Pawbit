package org.pawbit.app;
import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.RectF;
import android.view.View;

final class PuffView extends View {
    private final Paint paint = new Paint();
    private int pose;
    private int preview = -1;
    private boolean right;
    private final Runnable settle=()->{pose=7;invalidate();};
    private final Runnable rest=()->{pose=0;invalidate();};
    private final RectF rect = new RectF();
    PuffView(Context c) { super(c); setContentDescription("Пуф"); }
    void preview(int skin) { preview = skin; invalidate(); }
    void pat() {
        removeCallbacks(settle); removeCallbacks(rest);
        right=!right; pose=right?1:2; invalidate();
        postDelayed(settle,75);
        postDelayed(rest,155);
    }
    @Override protected void onDetachedFromWindow() {
        removeCallbacks(settle); removeCallbacks(rest); super.onDetachedFromWindow();
    }
    @Override protected void onDraw(Canvas c) {
        super.onDraw(c);
        float scale = Math.min(getWidth()/144f, getHeight()/112f);
        float w=144*scale, h=112*scale, x=(getWidth()-w)/2, y=(getHeight()-h)/2;
        rect.set(x,y,x+w,y+h);
        paint.setFilterBitmap(false);
        c.drawBitmap(preview < 0 ? GameStore.bitmap(pose==0?GameStore.moodPose():pose) : GameStore.preview(preview), null, rect, paint);
    }
}
