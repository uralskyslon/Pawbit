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
    private static final String[] TABS={"Питомец","Скины","Декор","Темы","Кейсы","Настройки","Ателье","Мои скины","Жизнь"};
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
    private int lifePage;
    private long foregroundStart;
    private static long remainingMillis;
    private TextView focusClock;
    private final Runnable focusTick=new Runnable(){public void run(){
        if(page!=8 || lifePage!=3 || focusClock==null) return;
        long end=Core.lifeGet(3),left=Math.max(0,end-System.currentTimeMillis()/1000);
        focusClock.setText(end==0?"Сессия не запущена":left==0?"Сессия завершена":String.format(java.util.Locale.ROOT,"%02d:%02d",left/60,left%60));
        if(end!=0 && left>0) handler.postDelayed(this,1000);
    }};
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
    @Override protected void onResume() { super.onResume(); foregroundStart=android.os.SystemClock.elapsedRealtime(); render(); LockNotice.update(this); Updates.check(this,false); }
    @Override protected void onPause() {
        if(foregroundStart!=0) {
            remainingMillis+=android.os.SystemClock.elapsedRealtime()-foregroundStart;
            int seconds=(int)(remainingMillis/1000); remainingMillis%=1000; foregroundStart=0;
            if(seconds>0) GameStore.lifeAction(this,7,seconds);
        }
        handler.removeCallbacks(tick); handler.removeCallbacks(moodTick); handler.removeCallbacks(focusTick); super.onPause();
    }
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
        handler.removeCallbacks(focusTick);
        root=new LinearLayout(this); root.setOrientation(LinearLayout.VERTICAL); root.setBackgroundColor(BG);
        root.setPadding(dp(14),dp(12),dp(14),0); setContentView(root);
        LinearLayout header=new LinearLayout(this); header.setGravity(Gravity.CENTER_VERTICAL);
        TextView menuButton=button("☰",false,()->{});
        menuButton.setContentDescription("Открыть меню");
        menuButton.setOnClickListener(v->showMenu(v)); add(header,menuButton,44,38,8);
        TextView title=label("Pawbit",24,TEXT); title.setTypeface(Typeface.DEFAULT,Typeface.BOLD); header.addView(title,new LinearLayout.LayoutParams(0,dp(34),1));
        TextView balance=label(GameStore.count(Core.get(0))+" кликов",13,0xff91e6ad); balance.setTypeface(Typeface.DEFAULT,Typeface.BOLD);
        balance.setPadding(dp(12),dp(8),dp(12),dp(8)); balance.setBackground(box(BUTTON,14)); header.addView(balance);
        TextView settings=button("★",page==5,()->{page=5;offset=0;render();});
        settings.setContentDescription("Настройки"); add(header,settings,42,38,0);
        add(root,header,-1,38,0);
        add(root,label(Core.petGet(4)==1?"Таппи":"Пуф",13,0xffff9aab),-1,26,8);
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
        else if(page==8) lifePage();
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
    private static final String[] ROOMS={"Тихая комната","Лесной домик","Звёздная студия","Тёплая мастерская"};
    private static final String[] FURNITURE={"Полка","Растение","Лампа","Подушка"};
    private void lifePage() {
        String[] sections={"Комната","Задания","Фокус","История","Резервная копия","Компаньон"};
        if(lifePage==0) {
            add(body,label("Жизнь компаньона",20,TEXT),-1,38,8);
            for(int i=0;i<sections.length;i++) {
                final int dest=i+1;
                add(body,button(sections[i]+"  ›",false,()->{lifePage=dest;render();}),-1,46,6);
            }
            return;
        }
        add(body,button("‹  Жизнь",false,()->{lifePage=0;render();}),-2,38,8);
        add(body,label(sections[lifePage-1],20,TEXT),-1,36,8);
        switch(lifePage) {
            case 1: {
                android.graphics.Bitmap pet=GameStore.bitmap(0);
                int[] raw=new int[144*112]; pet.getPixels(raw,0,144,0,0,144,112);
                ImageView scene=new ImageView(this);
                scene.setScaleType(ImageView.ScaleType.FIT_CENTER);
                scene.setImageBitmap(android.graphics.Bitmap.createBitmap(Core.roomFrame(raw),240,156,android.graphics.Bitmap.Config.ARGB_8888));
                scene.setLayerType(View.LAYER_TYPE_NONE,null);
                add(body,scene,-1,205,8);
                add(body,label("Интерьер",15,MUTED),-1,30,4);
                for(int i=0;i<4;i++) {
                    final int n=i;
                    add(body,button(ROOMS[i],Core.lifeGet(0)==i,()->{GameStore.lifeAction(this,0,n);render();}),-1,42,5);
                }
                add(body,label("Мебель",15,MUTED),-1,30,4);
                for(int i=0;i<4;i++) {
                    final int n=i; boolean on=(Core.lifeGet(1)&(1<<i))!=0;
                    add(body,button(FURNITURE[i]+(on?" · В комнате":" · Убрано"),on,
                        ()->{GameStore.lifeAction(this,1,n);render();}),-1,42,5);
                }
                break;
            }
            case 2:
                add(body,label("Задачи обновляются ежедневно или еженедельно по UTC. Награда поступает в баланс кликов.",14,MUTED),-1,-2,8);
                for(int i=0;i<Core.lifeGet(6);i++) {
                    final int n=i;
                    TextView task=button(Core.lifeText(i),false,()->{
                        long reward=GameStore.lifeAction(this,2,n);
                        message(reward>0?"Получено +"+reward:"Уже выполнено");render();
                    });
                    task.setOnLongClickListener(v->{
                        new AlertDialog.Builder(this).setTitle("Удалить задачу?")
                            .setNegativeButton("Отмена",null).setPositiveButton("Удалить",(d,w)->{
                                GameStore.lifeAction(this,6,n);render();
                            }).show(); return true;
                    });
                    add(body,task,-1,48,5);
                }
                add(body,button("+ Своя задача",false,this::createTask),-1,44,8);
                break;
            case 3: {
                focusClock=label("",22,TEXT); add(body,focusClock,-1,44,8);
                long end=Core.lifeGet(3);
                if(end==0) {
                    for(int minutes:new int[]{25,50}) {
                        add(body,button("Начать · "+minutes+" мин",false,()->{
                            GameStore.lifeAction(this,3,minutes);render();
                        }),-1,46,6);
                    }
                } else {
                    add(body,button("Получить награду",false,()->{
                        long reward=GameStore.lifeAction(this,4,0);
                        message(reward>0?"Получено +"+reward:"Сессия ещё идёт");render();
                    }),-1,46,6);
                    add(body,button("Отменить сессию",false,()->{GameStore.lifeAction(this,5,0);render();}),-1,46,6);
                }
                add(body,label("Фокус добровольный. Отмена не лишает прогресса.",14,MUTED),-1,-2,8);
                focusTick.run(); break;
            }
            case 4: {
                long date=Core.lifeGet(2)*1000;
                String first=java.text.DateFormat.getDateInstance().format(new java.util.Date(date));
                add(body,label("Знакомство · "+first,16,TEXT),-1,38,6);
                add(body,label(GameStore.petSummary(),14,MUTED),-1,-2,6);
                double hours=(Core.lifeGet(7)+(foregroundStart==0?0:(android.os.SystemClock.elapsedRealtime()-foregroundStart)/1000.0))/3600.0;
                add(body,label(String.format(java.util.Locale.getDefault(),"В Pawbit · %.1f ч",hours),16,TEXT),-1,38,6);
                add(body,label("Фокус-сессий · "+Core.lifeGet(4),16,TEXT),-1,38,6);
                int mask=(int)Core.lifeGet(5);
                String[] marks={"10 кликов","100 кликов","1000 кликов","10000 кликов","Привязанность 100","Первая фокус-сессия"};
                for(int i=0;i<marks.length;i++) add(body,label(((mask&(1<<i))!=0?"✓  ":"○  ")+marks[i],15,TEXT),-1,34,4);
                break;
            }
            case 5:
                add(body,label("Переноси прогресс файлом Pawbit. При импорте общие данные заменяются. Пользовательские паки и настройки устройства могут отличаться.",14,MUTED),-1,-2,10);
                add(body,button("Экспортировать",false,()->backupPicker(true)),-1,46,6);
                add(body,button("Импортировать",false,()->backupPicker(false)),-1,46,6);
                break;
            case 6:
                for(int i=0;i<2;i++) {
                    final int n=i;
                    add(body,button(i==0?"Пуф":"Таппи",Core.petGet(4)==i,()->{GameStore.species(this,n);render();}),-1,46,6);
                }
                break;
        }
    }
    private void createTask() {
        android.widget.LinearLayout fields=new android.widget.LinearLayout(this);
        fields.setOrientation(LinearLayout.VERTICAL); fields.setPadding(dp(20),dp(8),dp(20),0);
        EditText title=new EditText(this); title.setHint("Название задачи"); fields.addView(title);
        android.widget.CheckBox weekly=new android.widget.CheckBox(this); weekly.setText("Еженедельная"); fields.addView(weekly);
        new AlertDialog.Builder(this).setTitle("Новая задача").setView(fields).setNegativeButton("Отмена",null)
            .setPositiveButton("Добавить",(d,w)->{
                if(!GameStore.addTask(this,title.getText().toString(),weekly.isChecked(),weekly.isChecked()?200:50))
                    message("Проверь название или лимит задач");
                render();
            }).show();
    }
    private void backupPicker(boolean export) {
        Intent i=new Intent(export?Intent.ACTION_CREATE_DOCUMENT:Intent.ACTION_OPEN_DOCUMENT);
        i.addCategory(Intent.CATEGORY_OPENABLE); i.setType(export?"application/octet-stream":"*/*");
        if(export) i.putExtra(Intent.EXTRA_TITLE,"Pawbit-backup.pawbit");
        try {startActivityForResult(i,export?701:702);} catch(Exception e) {message("Выбор файла недоступен");}
    }
    @Override protected void onActivityResult(int request,int result,Intent data) {
        super.onActivityResult(request,result,data);
        if((request!=701 && request!=702) || result!=RESULT_OK || data==null || data.getData()==null) return;
        android.net.Uri uri=data.getData();
        if(request==701) {
            try(java.io.OutputStream out=getContentResolver().openOutputStream(uri)) {
                out.write(GameStore.exportBackup().getBytes(java.nio.charset.StandardCharsets.UTF_8)); message("Копия сохранена");
            } catch(Exception e) {message("Ошибка экспорта");}
        } else {
            try(java.io.InputStream in=getContentResolver().openInputStream(uri)) {
                java.io.ByteArrayOutputStream bytes=new java.io.ByteArrayOutputStream();
                byte[] buf=new byte[4096]; int n;
                while((n=in.read(buf))!=-1) {if(bytes.size()+n>100000) throw new java.io.IOException(); bytes.write(buf,0,n);}
                String content=bytes.toString("UTF-8");
                new AlertDialog.Builder(this).setTitle("Восстановить прогресс?")
                    .setMessage("Текущий прогресс будет заменён.").setNegativeButton("Отмена",null)
                    .setPositiveButton("Восстановить",(d,w)->{
                        message(GameStore.importBackup(this,content)?"Прогресс восстановлен":"Неверная копия");render();
                    }).show();
            } catch(Exception e) {message("Ошибка чтения копии");}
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
        int limit=new int[]{320,160,40}[collectionKind];
        int end=Math.min(limit,offset+8);
        add(body,label("Коллекция · "+collectionKindName()+" · "+offset+" / "+limit,13,MUTED),-1,30,4);
        for(int i=offset;i<end;i+=2) {
            LinearLayout row=new LinearLayout(this);
            for(int j=i;j<Math.min(end,i+2);j++) {
                final int id=collectionIndex(collectionKind,j);
                LinearLayout card=new LinearLayout(this); card.setOrientation(LinearLayout.VERTICAL);
                card.setBackground(box(CARD,14)); card.setPadding(dp(8),dp(7),dp(8),dp(7));
                ImageView image=new ImageView(this);
                if(collectionKind==0) image.setImageBitmap(android.graphics.Bitmap.createBitmap(Core.mobileFrame(id,0),144,112,android.graphics.Bitmap.Config.ARGB_8888));
                else if(collectionKind==1) {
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
    private int collectionIndex(int kind,int index) {
        if(kind==0) return index<256?index:408+index-256;
        if(kind==1) return index<128?256+index:472+index-128;
        return index<24?384+index:504+index-24;
    }
    private String collectionKindName() {return new String[]{"Скины","Шляпы","Темы"}[collectionKind];}
    private void mySkinsPage() {
        java.util.ArrayList<Integer> entries=new java.util.ArrayList<>();
        for(int i=0;i<SKINS.length;i++) if(Core.owned(0,i)!=0) entries.add(i);
        for(int i=0;i<320;i++) {int id=collectionIndex(0,i); if(Core.mobileGet(1000+id)!=0) entries.add(1000+id);}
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
        if(id>=408 && id<520) {
            int family=kind==0?(id-408)/8:kind==1?(id-472)/4:(id-504)/2;
            return new String[]{"Бездонный риф","Орбитальная станция","Пекарня","Чаща","Песчаный караван","Неоновый квартал","Ледяной архив","Часовая мастерская"}[Math.max(0,Math.min(7,family))];
        }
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
    private void showMenu(View anchor) {
        ScrollView scroll=new ScrollView(this);
        scroll.setBackground(box(SURFACE,16)); scroll.setClipToOutline(true);
        LinearLayout items=new LinearLayout(this); items.setOrientation(LinearLayout.VERTICAL);
        items.setPadding(dp(10),dp(10),dp(10),dp(8)); scroll.addView(items);
        int height=Math.min(dp(490),getResources().getDisplayMetrics().heightPixels-dp(110));
        android.widget.PopupWindow popup=new android.widget.PopupWindow(scroll,dp(210),height,true);
        popup.setBackgroundDrawable(box(SURFACE,16)); popup.setOutsideTouchable(true); popup.setElevation(dp(8));
        for(int i=0;i<TABS.length;i++) {
            final int p=i;
            add(items,tabButton(i,i==page,()->{popup.dismiss();page=p;offset=0;render();}),-1,42,4);
        }
        add(items,label(Core.petGet(4)==1?"Таппи":"Пуф",15,0xffff9aab),-1,28,2);
        add(items,label(GameStore.count(Core.get(0))+" кликов",14,0xff91e6ad),-1,26,2);
        popup.showAsDropDown(anchor,0,dp(4));
    }
    private final class IconView extends android.widget.ImageView {
        IconView(android.content.Context context,int kind,boolean selected) {
            super(context);
            int[] icons={R.drawable.tab_0,R.drawable.tab_1,R.drawable.tab_2,R.drawable.tab_3,
                R.drawable.tab_4,R.drawable.tab_5,R.drawable.tab_6,R.drawable.tab_7,R.drawable.tab_8};
            setImageResource(icons[Math.max(0,Math.min(kind,icons.length-1))]);
            setColorFilter(selected?0xffeee6ff:0xffaaa2bd);
            setScaleType(android.widget.ImageView.ScaleType.FIT_CENTER);
            if(getDrawable()!=null) getDrawable().setFilterBitmap(false);
        }
    }
    private void message(String text) { Toast.makeText(this,text,Toast.LENGTH_SHORT).show(); }
}
