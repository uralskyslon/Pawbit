package org.pawbit.app;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.ComponentName;
import android.content.Intent;
import android.graphics.Color;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Path;
import android.content.res.ColorStateList;
import android.graphics.drawable.RippleDrawable;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.os.Bundle;
import android.os.Handler;
import android.provider.Settings;
import android.content.pm.PackageManager;
import android.view.Gravity;
import android.view.View;
import android.widget.*;

public final class MainActivity extends Activity {
    private int BG=0xff151321, CARD=0xff211d31, TEXT=0xfff7f3ff, MUTED=0xffaaa2bd, ACCENT=0xff8b5cf6, BUTTON=0xff2c263d, OUTLINE=0xff403653, SURFACE=0xff191627;
    private int collectionKind, themeColor;
    private static final String[] TABS={"Питомец","Скины","Декор","Темы","Кейсы","Настройки","Ателье","Мои скины"};
    private static final String[] SKINS={"Графит","Лаванда","Мёд","Лазурь","Сумерки","Туман","Рубин","Лес","Аметист","Океан","Коралл","Мох","Пыльца","Кобальт","Орхидея","Слива","Нефрит","Лагуна","Гранат","Олива","Карамель","Сапфир","Ирис","Ягода","Сиринь","Бирюза","Роза","Шалфей","Янтарь","Ночь","Вереск","Вишня"};
    private static final String[] DECOR={"Бант","Росток","Корона","Камень","Фонарь","Медальон","Молоточек","Перо","Розетка","Клевер","Диадема","Опал","Маяк","Камея","Киянка","Перо льда","Шляпа","Побег","Венец","Рубин","Светляк","Амулет","Молот луны","Перо зари"};
    private static final String[] THEMES={"Коралл","Роза","Лагуна","Корица","Ночь","Лес","Гранат","Лёд","Песок","Ирис","Мята","Слива"};
    private static final int[] COLORS={0xffd87869,0xff784d72,0xff356d70,0xff80513f,0xff514b83,0xff526d44,0xff854958,0xff426b92,0xff735c45,0xff675786,0xff39776a,0xff6d515f};
    private final Handler handler=new Handler();
    private final Runnable moodTick=()->{
        if(this.page==0 && this.mood!=null) {
            this.mood.setText("Настроение · "+GameStore.mood());
            if(this.puff!=null) this.puff.invalidate();
        }
    };
    private LinearLayout root, body;
    private HorizontalScrollView nav;
    private PuffView puff;
    private TextView counter;
    private final TextView[] chestButtons=new TextView[2];
    private int page, offset;
    private final Runnable tick=new Runnable() { public void run() {
        if (page == 4) {
            updateChestButtons();
            long now=System.currentTimeMillis()/1000;
            if (Core.get(6)>now || Core.get(7)>now) handler.postDelayed(this, 1000);
        }
    }};
    @Override public void onCreate(Bundle b) {
        super.onCreate(b); GameStore.init(this);
        if (b != null) { page=b.getInt("page"); offset=b.getInt("offset"); }
        getWindow().setStatusBarColor(BG); getWindow().setNavigationBarColor(BG);
        render();
    }
    @Override protected void onSaveInstanceState(Bundle b) { super.onSaveInstanceState(b); b.putInt("page",page); b.putInt("offset",offset); }
    @Override protected void onResume() { super.onResume(); render(); LockNotice.update(this); Updates.check(this,false); }
    @Override protected void onPause() { handler.removeCallbacks(tick); handler.removeCallbacks(moodTick); super.onPause(); }
    private int dp(float n) { return Math.round(n*getResources().getDisplayMetrics().density); }
    private GradientDrawable box(int color, int radius) {
        GradientDrawable d=new GradientDrawable(); d.setColor(color); d.setCornerRadius(dp(radius)); d.setStroke(dp(1),mix(color,0xffffffff,9)); return d;
    }
    private TextView label(String t, int size, int color) {
        TextView v=new TextView(this); v.setText(t); v.setTextSize(size*1.04f); v.setTextColor(color); v.setGravity(Gravity.CENTER_VERTICAL); v.setIncludeFontPadding(false); return v;
    }
    private TextView button(String t, boolean selected, Runnable click) {
        TextView v=label(t,14,selected?TEXT:MUTED); v.setTypeface(Typeface.DEFAULT,selected?Typeface.BOLD:Typeface.NORMAL); v.setGravity(Gravity.CENTER); v.setPadding(dp(14),dp(9),dp(14),dp(9)); v.setMinHeight(dp(42));
        GradientDrawable shape=box(selected?ACCENT:BUTTON,12); shape.setStroke(dp(1),selected?0xffa78bfa:OUTLINE);
        v.setBackground(new RippleDrawable(ColorStateList.valueOf(0x33ffffff),shape,null)); v.setElevation(dp(selected?2:0)); v.setOnClickListener(w->click.run()); return v;
    }
    private void add(LinearLayout l, View v, int width, int height, int margin) {
        LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(width<0?width:dp(width),height<0?height:dp(height));
        p.setMargins(0,0,dp(margin),dp(margin)); l.addView(v,p);
    }
    private void render() {
        if (isFinishing()) return;
        themeColor=Core.themeColor();
        // Keep the application chrome consistent; collectible themes affect the pet and previews, not readability.
        BG=0xff151321; CARD=0xff211d31; ACCENT=0xff8b5cf6; BUTTON=0xff2c263d; OUTLINE=0xff403653; SURFACE=0xff191627;
        getWindow().setStatusBarColor(BG); getWindow().setNavigationBarColor(BG);
        handler.removeCallbacks(tick);
        root=new LinearLayout(this); root.setOrientation(LinearLayout.VERTICAL); root.setBackgroundColor(BG);
        root.setPadding(dp(14),dp(12),dp(14),0); setContentView(root);
        LinearLayout header=new LinearLayout(this); header.setGravity(Gravity.CENTER_VERTICAL);
        TextView title=label("Pawbit",24,TEXT); title.setTypeface(Typeface.DEFAULT,Typeface.BOLD); header.addView(title,new LinearLayout.LayoutParams(0,dp(34),1));
        TextView balance=label("✦  "+GameStore.count(Core.get(1))+" кликов",13,0xffd9c8ff); balance.setTypeface(Typeface.DEFAULT,Typeface.BOLD);
        balance.setPadding(dp(12),dp(8),dp(12),dp(8)); balance.setBackground(box(BUTTON,14)); header.addView(balance);
        add(root,header,-1,38,0);
        add(root,label("Твой маленький компаньон",12,MUTED),-1,22,8);
        nav=new HorizontalScrollView(this); nav.setHorizontalScrollBarEnabled(false); nav.setClipToPadding(false);
        LinearLayout row=new LinearLayout(this); row.setGravity(Gravity.CENTER_VERTICAL);
        for (int i=0;i<TABS.length;i++) {
            final int p=i; add(row,tabButton(i,i==page,()->{page=p;offset=0;render();}),-2,44,6);
        }
        nav.addView(row); add(root,nav,-1,50,10);
        ScrollView scroll=new ScrollView(this); scroll.setFillViewport(false);
        body=new LinearLayout(this); body.setOrientation(LinearLayout.VERTICAL); scroll.addView(body);
        root.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        if(page==0) gamePage();
        else if(page<=3) collectionPage(page-1);
        else if(page==4) {
            chestPage();
            long now=System.currentTimeMillis()/1000;
            if (Core.get(6)>now || Core.get(7)>now) handler.postDelayed(tick,1000);
        }
        else if(page==6) atelierPage();
        else if(page==7) mySkinsPage();
        else settingsPage();
    }
    private void gamePage() {
        LinearLayout card=new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setPadding(dp(10),dp(10),dp(10),dp(10));
        int theme=(int)Core.get(4);
        card.setBackground(box(CARD,18));
        puff=new PuffView(this);
        puff.setBackground(box(SURFACE,14));
        add(card,puff,-1,150,4);
        counter=label(GameStore.count(Core.get(1))+" кликов",17,TEXT);
        counter.setGravity(Gravity.CENTER); counter.setTextColor(0xffd9c8ff); counter.setTypeface(Typeface.DEFAULT,Typeface.BOLD); add(card,counter,-1,40,0);
        card.setOnClickListener(v->{ GameStore.tap(this); puff.pat();
            counter.setText(GameStore.count(Core.get(1))+" кликов");
            mood.setText("Настроение · "+GameStore.mood());
            petStatus.setText(GameStore.petSummary());
            handler.removeCallbacks(moodTick);
            handler.postDelayed(moodTick,1600);
            handler.postDelayed(moodTick,31000); });
        card.setContentDescription("Погладить Пуфа");
        add(body,card,-1,-2,8);
        mood=label("Настроение · "+GameStore.mood(),14,MUTED);
        add(body,mood,-1,36,6);
        petStatus=label(GameStore.petSummary(),13,MUTED);
        add(body,petStatus,-1,34,4);
        LinearLayout care=new LinearLayout(this);
        add(care,button("Покормить",false,()->care(1)),-2,40,6);
        add(care,button("Поиграть",false,()->care(2)),-2,40,6);
        add(care,button("Отдых",false,()->care(3)),-2,40,0);
        add(body,care,-1,44,8);
        add(body,label("Нажми на Пуфа, чтобы погладить и получить клики. Уход необязателен — питомец не пострадает, если ты занят.",13,MUTED),-1,-2,8);
    }
    private void care(int action) {
        if(GameStore.care(this,action)) {
            petStatus.setText(GameStore.petSummary());
            mood.setText("Настроение · "+GameStore.mood());
            if(puff!=null) puff.pat();
        }
    }
    private TextView mood, petStatus;
    private int mix(int a,int b,int percent) {
        int c=0xff000000;
        for(int shift=0;shift<=16;shift+=8) c|=((((a>>shift)&255)*(100-percent)+((b>>shift)&255)*percent)/100)<<shift;
        return c;
    }
    private void atelierPage() {
        LinearLayout filters=new LinearLayout(this);
        for(int k=0;k<3;k++) {
            final int kind=k;
            add(filters,button(new String[]{"Скины","Шляпы","Темы"}[k],collectionKind==k,
                ()->{collectionKind=kind;offset=0;render();}),-2,38,5);
        }
        add(body,filters,-1,44,4);
        int start=new int[]{0,256,384}[collectionKind], limit=new int[]{256,384,408}[collectionKind];
        int end=Math.min(limit,start+offset+8);
        add(body,label("Коллекция · "+collectionKindName()+" · "+offset+" / "+(limit-start),13,MUTED),-1,30,4);
        for(int i=start+offset;i<end;i+=2) {
            LinearLayout row=new LinearLayout(this);
            for(int j=i;j<Math.min(end,i+2);j++) {
                final int id=j;
                LinearLayout card=new LinearLayout(this); card.setOrientation(LinearLayout.VERTICAL);
                card.setBackground(box(CARD,14)); card.setPadding(dp(8),dp(7),dp(8),dp(7));
                ImageView image=new ImageView(this);
                if(id<256) image.setImageBitmap(android.graphics.Bitmap.createBitmap(Core.mobileFrame(id,0),144,112,android.graphics.Bitmap.Config.ARGB_8888));
                else if(id<384) {
                    int[] pixels=Core.atelierFrame(0,0,-1,-1,0);
                    GameStore.overlay(pixels,Core.mobileFrame(id,0));
                    image.setImageBitmap(android.graphics.Bitmap.createBitmap(pixels,144,112,android.graphics.Bitmap.Config.ARGB_8888));
                } else image.setBackground(box(Core.mobileColor(id),10));
                image.setScaleType(ImageView.ScaleType.FIT_CENTER); add(card,image,-1,64,0);
                boolean owned=Core.mobileGet(1000+id)!=0, selected=Core.mobileGet(collectionKind)==id;
                if(selected) { GradientDrawable chosen=box(0xff33264f,14); chosen.setStroke(dp(2),ACCENT); card.setBackground(chosen); }
                int rank=rarity(collectionKind,id);
                TextView name=label(Core.mobileName(id)+(selected?"  ✓":owned?"":"  🔒"),13,owned?TEXT:MUTED); name.setGravity(Gravity.CENTER);
                add(card,name,-1,25,0);
                TextView meta=label(rarityName(rank)+" · "+collectionName(collectionKind,id),10,rarityColor(rank)); meta.setGravity(Gravity.CENTER);
                add(card,meta,-1,18,0);
                card.setOnClickListener(v->{if(GameStore.mobileSelect(this,id)) render(); else message("Выпадает из сундука");});
                LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,dp(108),1);
                lp.setMargins(0,0,dp(6),dp(6)); row.addView(card,lp);
            }
            add(body,row,-1,-2,0);
        }
        LinearLayout pages=new LinearLayout(this);
        if(offset>0) add(pages,button("‹ Назад",false,()->{offset-=8;render();}),-2,38,8);
        if(end<limit) add(pages,button("Далее ›",false,()->{offset+=8;render();}),-2,38,8);
        add(body,pages,-1,44,4);
    }
    private String collectionKindName() {return new String[]{"Скины","Шляпы","Темы"}[collectionKind];}
    private void mySkinsPage() {
        java.util.ArrayList<Integer> entries=new java.util.ArrayList<>();
        for(int i=0;i<SKINS.length;i++) if(Core.owned(0,i)!=0) entries.add(i);
        for(int i=0;i<256;i++) if(Core.mobileGet(1000+i)!=0) entries.add(1000+i);
        add(body,label("Открытые скины · "+entries.size(),14,MUTED),-1,32,5);
        int end=Math.min(entries.size(),offset+8);
        for(int i=offset;i<end;i+=2) {
            LinearLayout row=new LinearLayout(this);
            for(int j=i;j<Math.min(end,i+2);j++) {
                final int entry=entries.get(j);
                final boolean mobile=entry>=1000;
                final int id=mobile?entry-1000:entry;
                LinearLayout card=new LinearLayout(this);
                card.setOrientation(LinearLayout.VERTICAL);
                card.setGravity(Gravity.CENTER);
                card.setPadding(dp(6),dp(5),dp(6),dp(5));
                card.setBackground(box(CARD,10));
                ImageView image=new ImageView(this);
                if(mobile) image.setImageBitmap(android.graphics.Bitmap.createBitmap(
                    Core.mobileFrame(id,0),144,112,android.graphics.Bitmap.Config.ARGB_8888));
                else image.setImageBitmap(GameStore.preview(id));
                image.setScaleType(ImageView.ScaleType.FIT_CENTER);
                add(card,image,-1,76,2);
                boolean selected=mobile?Core.mobileGet(0)==id:
                    Core.mobileGet(0)<0 && Core.get(3)==id;
                String name=mobile?Core.mobileName(id):SKINS[id];
                TextView title=label(name+(selected?" · ✓":""),12,selected?TEXT:MUTED);
                title.setGravity(Gravity.CENTER);
                add(card,title,-1,24,0);
                int rank=rarity(0,id);
                TextView meta=label(rarityName(rank)+" · "+collectionName(0,id),10,rarityColor(rank));
                meta.setGravity(Gravity.CENTER);
                add(card,meta,-1,18,0);
                card.setOnClickListener(v->{
                    if(mobile) {
                        if(GameStore.mobileSelect(this,id)) render();
                    } else if(GameStore.select(this,0,id)) {
                        GameStore.clearCustom(0);
                        render();
                    }
                });
                LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,dp(122),1);
                lp.setMargins(0,0,dp(6),dp(6));
                row.addView(card,lp);
            }
            add(body,row,-1,-2,0);
        }
        if(entries.isEmpty()) add(body,label("Пока нет открытых скинов. Открой их в коллекции или сундуках.",14,MUTED),-1,-2,8);
        LinearLayout pages=new LinearLayout(this);
        if(offset>0) add(pages,button("‹ Назад",false,()->{offset=Math.max(0,offset-8);render();}),-2,38,8);
        if(end<entries.size()) add(pages,button("Далее ›",false,()->{offset+=8;render();}),-2,38,8);
        add(body,pages,-1,44,4);
    }
    private void collectionPage(int kind) {
        String[] names=kind==0?SKINS:kind==1?DECOR:THEMES;
        int end=Math.min(names.length,offset+8);
        for(int i=offset;i<end;i++) {
            final int id=i;
            LinearLayout item=new LinearLayout(this); item.setGravity(Gravity.CENTER_VERTICAL);
            item.setPadding(dp(8),dp(4),dp(8),dp(4)); item.setBackground(box(CARD,12));
            if(kind==0) { PuffView icon=new PuffView(this); icon.preview(i); add(item,icon,54,46,8); }
            else {
                View icon=new View(this); icon.setBackground(box(kind==2?COLORS[i]:COLORS[i%12],8)); add(item,icon,32,32,10);
            }
            boolean owned=Core.owned(kind,i)!=0;
            boolean selected=Core.mobileGet(kind)<0 && (kind==0?Core.get(3)==i:kind==1?Core.get(5)==i+1:Core.get(4)==i);
            String detail=selected?"Выбрано":owned?"Выбрать":kind==0 && i<8?(i*100)+" кликов":"Из сундука";
            LinearLayout info=new LinearLayout(this); info.setOrientation(LinearLayout.VERTICAL);
            TextView name=label(names[i]+"  ·  "+detail,14,TEXT);
            TextView meta=label(rarityName(rarity(kind,id))+" · "+collectionName(kind,id),10,rarityColor(rarity(kind,id)));
            info.addView(name); info.addView(meta);
            item.addView(info,new LinearLayout.LayoutParams(0,-2,1));
            item.setOnClickListener(v->{ if(Core.owned(kind,id)!=0 || (kind==0 && id<8)) {
                if(GameStore.select(this,kind,id)) { GameStore.clearCustom(kind); render(); }
                else message("Недостаточно кликов");
            }});
            add(body,item,-1,54,5);
        }
        LinearLayout pages=new LinearLayout(this);
        if(offset>0) add(pages,button("‹ Назад",false,()->{offset-=8;render();}),-2,38,8);
        if(end<names.length) add(pages,button("Далее ›",false,()->{offset+=8;render();}),-2,38,8);
        add(body,pages,-1,44,4);
    }
    private void chestPage() {
        long now=System.currentTimeMillis()/1000;
        add(body,label("Доступно кликов  "+Core.get(2),16,TEXT),-1,38,8);
        add(body,label("Выбери сундук и дождись, пока лента остановится на твоей награде.",13,MUTED),-1,-2,6);
        for(int i=0;i<2;i++) {
            final boolean rare=i==1; int cost=rare?5000:2000;
            long left=Math.max(0,Core.get(rare?7:6)-now);
            String status=left>0?String.format(java.util.Locale.ROOT,"%02d:%02d",left/60,left%60):Core.get(2)>=cost?"Открыть":"Не хватает кликов";
            chestButtons[i]=button((rare?"✦ Редкий сундук":"✧ Обычный сундук")+" · "+cost+" · "+status,false,()->openChest(rare));
            add(body,chestButtons[i],-1,56,8);
        }
        add(body,label("Каждый сундук открывается раз в 30 минут.",14,MUTED),-1,-2,6);
    }
    private String rewardName(int reward) {
        if(reward>=1000) return Core.mobileName(reward-1000);
        if(reward>=200) return THEMES[Math.min(THEMES.length-1,reward-200)];
        if(reward>=100) return DECOR[Math.min(DECOR.length-1,reward-100)];
        return SKINS[Math.max(0,Math.min(SKINS.length-1,reward))];
    }
    private void openChest(boolean rare) {
        int reward=GameStore.chest(this,rare);
        if(reward<0) { message("Сундук пока недоступен или не хватает кликов"); render(); return; }
        final String won=rewardName(reward);
        final int rank=rarity(reward>=1000?1:reward>=200?2:0,reward>=1000?reward-1000:reward>=200?reward-200:reward>=100?reward-100:reward);
        LinearLayout panel=new LinearLayout(this); panel.setOrientation(LinearLayout.VERTICAL);
        panel.setPadding(dp(16),dp(14),dp(16),dp(10)); panel.setBackground(box(CARD,18));
        TextView heading=label(rare?"Открываем редкий сундук":"Открываем сундук",18,TEXT);
        heading.setGravity(Gravity.CENTER); panel.addView(heading,new LinearLayout.LayoutParams(-1,dp(38)));
        TextView hint=label("Лента прокручивается — награда пока скрыта",14,MUTED); hint.setGravity(Gravity.CENTER);
        panel.addView(hint,new LinearLayout.LayoutParams(-1,dp(28)));
        HorizontalScrollView viewport=new HorizontalScrollView(this); viewport.setHorizontalScrollBarEnabled(false);
        LinearLayout strip=new LinearLayout(this); strip.setGravity(Gravity.CENTER_VERTICAL);
        java.util.Random random=new java.util.Random(System.nanoTime());
        String[] pool={"Лесной росток","Лунная шляпа","Коралловый бант","Звёздная пыль","Мятный шарф","Сладкий кекс","Янтарный венец","Снежный друг"};
        for(int i=0;i<34;i++) {
            String item=i==30?won:pool[random.nextInt(pool.length)];
            TextView tile=label(item,13,MUTED);
            tile.setGravity(Gravity.CENTER); tile.setPadding(dp(12),dp(8),dp(12),dp(8));
            tile.setBackground(box(BG,12));
            LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(dp(124),dp(86));
            lp.setMargins(dp(4),0,dp(4),0); strip.addView(tile,lp);
        }
        viewport.addView(strip); panel.addView(viewport,new LinearLayout.LayoutParams(-1,dp(92)));
        TextView result=label(" ",15,TEXT); result.setGravity(Gravity.CENTER);
        panel.addView(result,new LinearLayout.LayoutParams(-1,dp(54)));
        AlertDialog dialog=new AlertDialog.Builder(this).setView(panel).setCancelable(true).create();
        dialog.show();
        viewport.post(()->{
            int target=dp(30*132 - 132);
            final long started=android.os.SystemClock.uptimeMillis();
            final Runnable[] animation=new Runnable[1];
            animation[0]=()->{
                if(!dialog.isShowing()) return;
                float t=Math.min(1f,(android.os.SystemClock.uptimeMillis()-started)/2600f);
                float eased=1f-(float)Math.pow(1f-t,4);
                viewport.scrollTo((int)(target*eased),0);
                if(t<1f) handler.postDelayed(animation[0],16);
                else {
                    // Reveal the winning tile only after the reel has completely stopped.
                    TextView winningTile=(TextView)strip.getChildAt(30);
                    winningTile.setText(won);
                    winningTile.setTextColor(rarityColor(rank));
                    winningTile.setTypeface(Typeface.DEFAULT,Typeface.BOLD);
                    winningTile.setBackground(box(mix(ACCENT,0xffffffff,24),14));
                    hint.setText("✦  Награда получена!");
                    result.setText(won+"  ·  "+rarityName(rank)+"\n"+collectionName(reward>=1000?1:reward>=100?1:0,reward>=1000?reward-1000:reward>=200?reward-200:reward>=100?reward-100:reward));
                    result.setTextColor(rarityColor(rank));
                    render();
                }
            };
            handler.post(animation[0]);
        });
    }
    private void updateChestButtons() {
        long now=System.currentTimeMillis()/1000;
        for (int i=0;i<2;i++) {
            if (chestButtons[i]==null) continue;
            long left=Math.max(0,Core.get(6+i)-now);
            int cost=i==0?2000:5000;
            String status=left>0?String.format(java.util.Locale.ROOT,"%02d:%02d",left/60,left%60):Core.get(2)>=cost?"Открыть":"Не хватает кликов";
            chestButtons[i].setText((i==0?"Обычный":"Редкий")+" · "+cost+" · "+status);
        }
    }
    private int rarity(int kind,int id) {
        int value=Math.floorMod(id*17+kind*23,100);
        return value<42?0:value<70?1:value<88?2:value<97?3:4;
    }
    private String rarityName(int rank) {
        return new String[]{"Обычная","Необычная","Редкая","Эпическая","Легендарная"}[Math.max(0,Math.min(4,rank))];
    }
    private int rarityColor(int rank) {
        return new int[]{0xffb7becb,0xff75c98a,0xff62a8ed,0xffbd83e8,0xffffc45c}[Math.max(0,Math.min(4,rank))];
    }
    private String collectionName(int kind,int id) {
        int group=Math.floorMod(id/5+kind*2,5);
        return new String[]{"Лесные друзья","Домашний уют","Звёздный сад","Сладкие мечты","Сказочная ночь"}[group];
    }
    private void settingsPage() {
        Switch lock=new Switch(this);
        lock.setText("Пуф в уведомлении экрана блокировки"); lock.setTextColor(TEXT);
        lock.setChecked(LockNotice.enabled(this));
        lock.setOnCheckedChangeListener((v,on)->{
            if(on && checkSelfPermission(android.Manifest.permission.POST_NOTIFICATIONS)!=PackageManager.PERMISSION_GRANTED) {
                requestPermissions(new String[]{android.Manifest.permission.POST_NOTIFICATIONS},418);
            } else LockNotice.enable(this,on);
        });
        add(body,lock,-1,48,6);
        Switch auto=new Switch(this);
        auto.setText("Автопроверка и загрузка обновлений");
        auto.setTextColor(TEXT); auto.setChecked(Updates.automatic(this));
        auto.setOnCheckedChangeListener((v,checked)->Updates.setAutomatic(this,checked));
        add(body,auto,-1,48,6);
        add(body,button("Проверить обновления",false,()->Updates.check(this,true)),-1,44,6);
        add(body,button("Установить скачанный APK",false,()->{
            if(new java.io.File(getCacheDir(),"verified-update.apk").isFile()) Updates.install(this);
            else message("Сначала проверьте обновления");
        }),-1,44,10);
        add(body,label("Системные нажатия",17,TEXT),-1,36,4);
        add(body,label("Спецвозможности считают доступные нажатия, изменения текста, прокрутки, кнопки громкости и выключение экрана. Кнопка питания напрямую недоступна.",14,MUTED),-1,-2,10);
        add(body,button("Настроить доступ",false,()->new AlertDialog.Builder(this)
            .setTitle("Доступ к событиям нажатий")
            .setMessage("Pawbit считает доступные события нажатий, ввода, прокрутки, громкости и выключения экрана. Текст и содержимое экрана не читаются. Ввод может включать вставку текста, а выключение экрана — таймер. Доступ можно отключить в настройках Android.")
            .setNegativeButton("Отмена",null).setPositiveButton("Открыть настройки",(d,w)->{
                try { startActivity(new Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS)); }
                catch(Exception e) { message("Настройки недоступны"); }
            }).show()),-1,44,12);
        add(body,label("Виджеты",17,TEXT),-1,34,4);
        add(body,label("На главном экране удерживай свободное место и выбери Pawbit 1×1 или 2×2. Виджет блокировки доступен в редакторе экрана блокировки, если прошивка поддерживает сторонние виджеты.",14,MUTED),-1,-2,8);
        add(body,label("Прогресс хранится на устройстве.",14,MUTED),-1,-2,8);
    }
    @Override public void onRequestPermissionsResult(int code,String[] permissions,int[] results) {
        super.onRequestPermissionsResult(code,permissions,results);
        if(code==418) {
            LockNotice.enable(this,results.length>0 && results[0]==PackageManager.PERMISSION_GRANTED);
            render();
        }
    }
    private View tabButton(int index,boolean selected,Runnable click) {
        LinearLayout item=new LinearLayout(this); item.setGravity(Gravity.CENTER); item.setOrientation(LinearLayout.HORIZONTAL);
        item.setPadding(dp(12),dp(8),dp(12),dp(8));
        GradientDrawable shape=box(selected?0xff39275f:BUTTON,13); shape.setStroke(dp(1),selected?ACCENT:OUTLINE);
        item.setBackground(new RippleDrawable(ColorStateList.valueOf(0x33ffffff),shape,null));
        IconView icon=new IconView(this,index,selected); item.addView(icon,new LinearLayout.LayoutParams(dp(19),dp(19)));
        TextView title=label(TABS[index],13,selected?TEXT:MUTED); title.setTypeface(Typeface.DEFAULT,selected?Typeface.BOLD:Typeface.NORMAL);
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-2,-2); lp.leftMargin=dp(7); item.addView(title,lp);
        item.setOnClickListener(v->click.run()); item.setContentDescription(TABS[index]); return item;
    }
    private final class IconView extends View {
        private final int kind; private final Paint p=new Paint(3);
        IconView(android.content.Context context,int kind,boolean selected) { super(context); this.kind=kind; p.setColor(selected?0xffeee6ff:0xffaaa2bd); p.setStyle(Paint.Style.STROKE); p.setStrokeWidth(dp(1.8f)); p.setStrokeCap(Paint.Cap.ROUND); p.setStrokeJoin(Paint.Join.ROUND); }
        private void line(Canvas c,float x1,float y1,float x2,float y2){c.drawLine(x1,y1,x2,y2,p);}
        @Override protected void onDraw(Canvas raw) {
            super.onDraw(raw); Canvas c=raw; c.save(); c.scale(getWidth()/24f,getHeight()/24f);
            Path path=new Path();
            switch(kind) {
                case 0: path.moveTo(3,11);path.lineTo(12,3);path.lineTo(21,11);path.lineTo(19,11);path.lineTo(19,21);path.lineTo(14,21);path.lineTo(14,15);path.lineTo(10,15);path.lineTo(10,21);path.lineTo(5,21);path.lineTo(5,11);path.close();c.drawPath(path,p);break;
                case 1: for(int y=4;y<=14;y+=10)for(int x=4;x<=14;x+=10)c.drawRoundRect(x,y,x+6,y+6,1.5f,1.5f,p);break;
                case 2: path.moveTo(3,15);path.quadTo(12,12,21,15);path.lineTo(20,18);path.lineTo(4,18);path.close();c.drawPath(path,p);c.drawRoundRect(7,5,17,15,2,2,p);line(c,7,8,17,8);break;
                case 3: path.moveTo(12,2);path.lineTo(14.5f,9);path.lineTo(22,9);path.lineTo(16,14);path.lineTo(18,22);path.lineTo(12,17);path.lineTo(6,22);path.lineTo(8,14);path.lineTo(2,9);path.lineTo(9.5f,9);path.close();c.drawPath(path,p);break;
                case 4: c.drawRoundRect(3,8,21,20,2,2,p);path.moveTo(3,9);path.lineTo(7,4);path.lineTo(17,4);path.lineTo(21,9);c.drawPath(path,p);line(c,12,8,12,20);break;
                case 5: c.drawCircle(12,12,7,p);c.drawCircle(12,12,2.5f,p);for(int a=0;a<8;a++){double t=a*Math.PI/4;line(c,12+(float)Math.cos(t)*9,12+(float)Math.sin(t)*9,12+(float)Math.cos(t)*11,12+(float)Math.sin(t)*11);}break;
                case 6: line(c,5,19,17,7);line(c,14,5,19,10);line(c,4,5,4,9);line(c,2,7,6,7);line(c,19,16,19,20);line(c,17,18,21,18);c.drawCircle(17,6,1.5f,p);break;
                default: c.drawRoundRect(3,4,18,19,2,2,p);c.drawRoundRect(6,7,21,22,2,2,p);line(c,9,12,18,12);line(c,9,16,18,16);break;
            }
            c.restore();
        }
    }
    private void message(String text) { Toast.makeText(this,text,Toast.LENGTH_SHORT).show(); }
}
