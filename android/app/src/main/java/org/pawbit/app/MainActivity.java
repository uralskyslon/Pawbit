package org.pawbit.app;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.ComponentName;
import android.content.Intent;
import android.graphics.Color;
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
    private int BG=0xff1e2129, CARD=0xff292e39, TEXT=0xffeeeaf0, MUTED=0xffaeb7ca, ACCENT=0xff7897b9;
    private int collectionKind, themeColor;
    private static final String[] TABS={"Играть","Скины","Декор","Темы","Сундуки","Настройки","Ателье","Мои скины"};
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
        GradientDrawable d=new GradientDrawable(); d.setColor(color); d.setCornerRadius(dp(radius)); return d;
    }
    private TextView label(String t, int size, int color) {
        TextView v=new TextView(this); v.setText(t); v.setTextSize(size); v.setTextColor(color); v.setGravity(Gravity.CENTER_VERTICAL); return v;
    }
    private TextView button(String t, boolean selected, Runnable click) {
        TextView v=label(t,14,TEXT); v.setGravity(Gravity.CENTER); v.setPadding(dp(12),dp(8),dp(12),dp(8));
        v.setBackground(box(selected ? ACCENT : CARD, 10)); v.setOnClickListener(w->click.run()); return v;
    }
    private void add(LinearLayout l, View v, int width, int height, int margin) {
        LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(width<0?width:dp(width),height<0?height:dp(height));
        p.setMargins(0,0,dp(margin),dp(margin)); l.addView(v,p);
    }
    private void render() {
        if (isFinishing()) return;
        themeColor=Core.themeColor();
        BG=mix(themeColor,0xff20242d,87);
        CARD=mix(BG,0xffffffff,8);
        ACCENT=mix(BG,0xffffffff,33);
        getWindow().setStatusBarColor(BG); getWindow().setNavigationBarColor(BG);
        handler.removeCallbacks(tick);
        root=new LinearLayout(this); root.setOrientation(LinearLayout.VERTICAL); root.setBackgroundColor(BG);
        root.setPadding(dp(14),dp(12),dp(14),0); setContentView(root);
        TextView title=label("Pawbit",20,TEXT); title.setTypeface(Typeface.DEFAULT,Typeface.BOLD); add(root,title,-1,34,8);
        nav=new HorizontalScrollView(this); nav.setHorizontalScrollBarEnabled(false);
        LinearLayout row=new LinearLayout(this);
        for (int i=0;i<TABS.length;i++) {
            final int p=i; add(row,button(TABS[i],i==page,()->{page=p;offset=0;render();}),-2,38,6);
        }
        nav.addView(row); add(root,nav,-1,48,8);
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
        card.setBackground(box(CARD,12));
        puff=new PuffView(this);
        puff.setBackground(box(BG,10));
        add(card,puff,-1,150,4);
        counter=label(GameStore.count(Core.get(1))+" кликов",17,TEXT);
        counter.setGravity(Gravity.CENTER); add(card,counter,-1,36,0);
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
                card.setBackground(box(CARD,10)); card.setPadding(dp(6),dp(4),dp(6),dp(4));
                ImageView image=new ImageView(this);
                if(id<256) image.setImageBitmap(android.graphics.Bitmap.createBitmap(Core.mobileFrame(id,0),144,112,android.graphics.Bitmap.Config.ARGB_8888));
                else if(id<384) {
                    int[] pixels=Core.atelierFrame(0,0,-1,-1,0);
                    GameStore.overlay(pixels,Core.mobileFrame(id,0));
                    image.setImageBitmap(android.graphics.Bitmap.createBitmap(pixels,144,112,android.graphics.Bitmap.Config.ARGB_8888));
                } else image.setBackground(box(Core.mobileColor(id),10));
                image.setScaleType(ImageView.ScaleType.FIT_CENTER); add(card,image,-1,64,0);
                boolean owned=Core.mobileGet(1000+id)!=0, selected=Core.mobileGet(collectionKind)==id;
                if(selected) card.setBackground(box(ACCENT,10));
                TextView name=label(Core.mobileName(id)+(selected?" · ✓":owned?"":" · 🔒"),13,owned?TEXT:MUTED); name.setGravity(Gravity.CENTER);
                add(card,name,-1,32,0);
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
                add(card,title,-1,34,0);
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
            TextView name=label(names[i]+"  ·  "+detail,14,TEXT); item.addView(name,new LinearLayout.LayoutParams(0,-2,1));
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
        for(int i=0;i<2;i++) {
            final boolean rare=i==1; int cost=rare?5000:2000;
            long left=Math.max(0,Core.get(rare?7:6)-now);
            String status=left>0?String.format(java.util.Locale.ROOT,"%02d:%02d",left/60,left%60):Core.get(2)>=cost?"Открыть":"Не хватает кликов";
            chestButtons[i]=button((rare?"Редкий":"Обычный")+" · "+cost+" · "+status,false,()->{
                int reward=GameStore.chest(this,rare);
                if(reward>=0) {
                    String name=reward>=1000?Core.mobileName(reward-1000):reward>=200?THEMES[reward-200]:reward>=100?DECOR[reward-100]:SKINS[reward];
                    new AlertDialog.Builder(this).setTitle("Получено").setMessage(name).setPositiveButton("ОК",null).show();
                    render();
                }
            });
            add(body,chestButtons[i],-1,52,8);
        }
        add(body,label("Каждый сундук открывается раз в 30 минут.",14,MUTED),-1,-2,6);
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
    private void message(String text) { Toast.makeText(this,text,Toast.LENGTH_SHORT).show(); }
}
