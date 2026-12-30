#!/usr/bin/env python3
"""Build original animated raster packs for Pawbit. No external dependencies."""
from pathlib import Path
import math

ROOT = Path(__file__).resolve().parents[1] / "collections"
FAMILIES = [
    ("abyss", "Бездонный риф", ["Наутилус","Медуза","Коралл","Жемчуг","Касатка","Прилив","Фонарь","Глубина"], ["#4387a1","#4b5c9e","#32a99b","#b082a9"], 0),
    ("orbit", "Орбитальная станция", ["Комета","Пульсар","Туманность","Квазар","Луна","Зенит","Метеор","Спектр"], ["#7965bd","#465b9e","#b55b9b","#5597b8"], 1),
    ("bakery", "Пекарня", ["Булочка","Меренга","Круассан","Какао","Ваниль","Ягодник","Мёд","Корица"], ["#c18651","#bc7190","#d29a63","#a46c58"], 2),
    ("grove", "Чаща", ["Папоротник","Шишка","Лишайник","Мох","Жёлудь","Роса","Грибок","Ива"], ["#63895c","#8a8a48","#538d7e","#9d7450"], 3),
    ("dune", "Песчаный караван", ["Бархан","Скарабей","Мираж","Оазис","Яшма","Песок","Пальма","Закат"], ["#bd8455","#a96c5a","#c19a55","#718c91"], 4),
    ("neon", "Неоновый квартал", ["Импульс","Лазер","Вольт","Пиксель","Шум","Реле","Плазма","Трасса"], ["#8b57b5","#3b97a4","#bd5894","#5266b4"], 5),
    ("rime", "Ледяной архив", ["Иней","Снегирь","Кристалл","Ледник","Метель","Север","Снежинка","Полюс"], ["#6a9cbb","#8499bd","#61a8ae","#887cb3"], 6),
    ("brass", "Часовая мастерская", ["Шестерня","Маятник","Завод","Пружина","Латунь","Анкер","Шпиль","Хронометр"], ["#ad7950","#887452","#976a64","#617e82"], 7),
]

class Art:
    def __init__(self): self.p = [["."] * 36 for _ in range(28)]
    def dot(self,x,y,c):
        if 0 <= x < 36 and 0 <= y < 28: self.p[y][x]=c
    def box(self,x,y,w,h,c):
        for yy in range(y,y+h):
            for xx in range(x,x+w): self.dot(xx,yy,c)
    def oval(self,x,y,w,h,c):
        for yy in range(h):
            for xx in range(w):
                if (2*xx+1-w)**2*h*h+(2*yy+1-h)**2*w*w <= w*w*h*h: self.dot(x+xx,y+yy,c)
    def line(self,x,y,xx,yy,c):
        n=max(abs(xx-x),abs(yy-y),1)
        for i in range(n+1): self.dot(round(x+(xx-x)*i/n),round(y+(yy-y)*i/n),c)
    def poly(self,pts,c):
        for y in range(28):
            hits=[]
            for (x1,y1),(x2,y2) in zip(pts,pts[1:]+pts[:1]):
                if min(y1,y2)<=y<max(y1,y2): hits.append(x1+(y-y1)*(x2-x1)/(y2-y1))
            hits.sort()
            for a,b in zip(hits[::2],hits[1::2]):
                for x in range(math.ceil(a),math.floor(b)+1): self.dot(x,y,c)
        for (x,y),(xx,yy) in zip(pts,pts[1:]+pts[:1]): self.line(x,y,xx,yy,c)
    def rows(self): return "\n".join("".join(r) for r in self.p)

def badge(a,x,y,f,c="A"):
    if f==0: # spiral shell
        a.oval(x,y,5,5,c); a.dot(x+2,y+2,"E"); a.dot(x+3,y+1,"E")
    elif f==1: # star
        a.line(x+2,y,x+2,y+4,c); a.line(x,y+2,x+4,y+2,c); a.dot(x+1,y+1,c)
    elif f==2: # icing
        a.box(x,y+1,5,2,c); a.dot(x+1,y,c); a.dot(x+3,y+3,c)
    elif f==3: # leaf
        a.line(x,y+4,x+4,y,c); a.line(x,y+2,x+2,y,c); a.line(x+2,y+4,x+4,y+2,c)
    elif f==4: # diamond
        a.line(x+2,y,x,y+2,c); a.line(x,y+2,x+2,y+4,c); a.line(x+2,y+4,x+4,y+2,c); a.line(x+4,y+2,x+2,y,c)
    elif f==5: # bolt
        a.line(x+3,y,x+1,y+2,c); a.line(x+1,y+2,x+3,y+2,c); a.line(x+3,y+2,x+1,y+4,c)
    elif f==6: # snowflake
        a.line(x+2,y,x+2,y+4,c); a.line(x,y+1,x+4,y+3,c); a.line(x,y+3,x+4,y+1,c)
    else: # cog
        a.oval(x,y,5,5,c); a.dot(x+2,y+2,"E"); a.dot(x+2,y,c); a.dot(x,y+2,c)

def puff(f,v,pose):
    a=Art()
    # Each family has a different silhouette, equipment and surface.
    if f==0:  # reef: flowing fins
        a.poly([(2,10),(7,8),(9,17),(1,19),(4,15)],"E")
        a.poly([(2,11),(6,10),(7,16),(2,17),(5,14)],"A")
        a.poly([(26,11),(34,8),(32,15),(35,18),(26,18)],"E")
        a.poly([(27,12),(32,10),(30,15),(33,17),(27,16)],"A")
    elif f==1:  # orbit: aerial and helmet ring
        a.line(20,8,23,2,"E"); a.oval(21,0,4,4,"A"); a.dot(22,0,"H")
        a.oval(2,5,29,20,"E"); a.oval(3,6,27,18,"A")
    elif f==2:  # bakery: three risen lobes
        for x,y in ((5,5),(12,3),(20,5)):
            a.oval(x,y,10,11,"E"); a.oval(x+1,y+1,8,9,"L")
    elif f==3:  # grove: leaves and branch
        a.line(16,9,16,3,"E"); a.poly([(16,5),(10,1),(10,5),(15,8)],"A")
        a.poly([(17,6),(22,1),(23,4),(18,8)],"L")
    elif f==4:  # dune: shell horns
        a.poly([(5,12),(4,4),(9,7),(11,12)],"E")
        a.poly([(6,11),(5,6),(9,8),(10,12)],"A")
        a.poly([(22,12),(25,5),(29,3),(28,12)],"E")
        a.poly([(23,11),(26,6),(28,5),(27,11)],"A")
    elif f==5:  # neon: angular receiver
        a.box(4,5,5,7,"E"); a.box(5,6,3,5,"A")
        a.box(24,5,5,7,"E"); a.box(25,6,3,5,"A")
    elif f==6:  # rime: crystal crown
        for x,y in ((7,5),(13,2),(20,4)):
            a.poly([(x,11),(x-1,y+2),(x+2,y),(x+5,y+3),(x+4,11)],"E")
            a.poly([(x+1,10),(x,y+3),(x+2,y+1),(x+3,10)],"L")
    else:  # brass: winding key and rivets
        a.line(16,8,16,3,"E"); a.oval(12,1,9,4,"E"); a.oval(14,2,5,2,"A")
        a.box(2,11,4,8,"E"); a.box(3,12,3,6,"A")
    if f==5:
        a.poly([(5,7),(26,7),(31,11),(31,19),(26,23),(6,23),(3,19),(3,11)],"E")
        a.poly([(6,8),(25,8),(30,12),(30,18),(25,22),(6,22),(4,18),(4,12)],"S")
        a.poly([(7,8),(25,8),(29,12),(29,17),(25,20),(6,20),(5,16),(5,12)],"B")
    elif f==6:
        a.poly([(6,8),(23,6),(30,12),(28,20),(20,23),(7,22),(3,15)],"E")
        a.poly([(7,9),(23,7),(29,12),(27,19),(19,22),(7,21),(4,15)],"S")
        a.poly([(7,9),(23,8),(28,12),(26,18),(8,20),(5,15)],"B")
    elif f==4:
        a.oval(3,5,28,20,"E"); a.oval(4,6,26,18,"S"); a.oval(5,6,24,15,"B")
        a.line(6,17,10,20,"A"); a.line(24,19,28,15,"A")
    elif f==7:
        a.oval(3,6,28,18,"E"); a.oval(4,7,26,16,"A"); a.oval(5,8,24,13,"B")
        for x in (6,25): a.dot(x,17,"H")
    else:
        a.oval(3,6,28,18,"E"); a.oval(4,7,26,16,"S"); a.oval(4,7,26,14,"B")
        if f==1: a.line(5,19,26,21,"A")
        if f==2:
            for x in range(6,26): a.dot(x,10+(x//3)%2,"L")
    a.oval(7,8,9,3,"L"); a.box(9,8,4,1,"H"); a.dot(14,9,"H")
    # Textiles vary with each collection and edition.
    for y in range(10,20):
        for x in range(6,28):
            if a.p[y][x]!="B" or 8<=y<=16 and 9<=x<=24: continue
            if (x*(f+1)+y*(v+2))%13==0: a.dot(x,y,"L")
    for x in (9,21):
        if pose==3 or (pose==6 and x==21):
            a.line(x,14,x+3,15,"E")
        else:
            a.oval(x,12,4,5,"E"); a.dot(x+1,12,"H"); a.dot(x+2,15,"L")
    a.line(15,17,17,18,"E"); a.line(17,18,19,17,"E")
    a.oval(6,17,3,2,"A"); a.oval(24,17,3,2,"A")
    badge(a,15,7,f)
    # Eight distinct editions add different small ornaments.
    if v%4==0: a.dot(7,16,"A"); a.dot(27,16,"A")
    elif v%4==1: a.line(6,16,8,17,"A"); a.line(25,17,27,16,"A")
    elif v%4==2: a.dot(8,18,"H"); a.dot(25,18,"H"); a.dot(16,10,"A")
    else: a.line(13,10,15,11,"A"); a.line(18,11,20,10,"A")
    # Match the desktop head proportions while keeping the keyboard unchanged.
    old=[row[:] for row in a.p]
    for y in range(20):
        for x in range(36):
            sx=round(18+(x-18)*10/9); sy=round(20+(y-20)*10/9)
            a.p[y][x]=old[sy][sx] if 0<=sx<36 and 0<=sy<28 else "."
    # Desk and moving paws.
    a.box(3,23,29,4,"E"); a.box(4,23,27,3,"S")
    for x in range(5,30,3): a.box(x,23,2,1,"L")
    a.box(12,26,12,1,"L")
    left,right= ((22,20) if pose==1 else (20,22) if pose==2 else (19,19) if pose==4 else (22,22) if pose==5 else (21,21))
    for x,y in ((7,left),(21,right)):
        a.box(x+2,19,3,max(1,y-17),"S")
        a.oval(x,y,7,5,"E"); a.oval(x+1,y+1,5,3,"B"); a.dot(x+2,y+1,"L"); a.dot(x+3,y+3,"A")
    return a.rows()

def hat(f,v):
    a=Art()
    if v==0:
        a.box(12,3,12,5,"E"); a.box(13,3,10,4,"B"); a.box(13,6,10,1,"A")
    elif v==1:
        a.oval(11,2,14,7,"E"); a.oval(12,3,12,5,"B")
    elif v==2:
        a.box(12,4,12,4,"E"); a.box(13,4,10,3,"B")
        for x in (13,17,21): a.line(x,4,x+1,1,"A")
    else:
        a.oval(12,2,12,7,"E"); a.oval(13,3,10,5,"B"); a.box(12,6,12,1,"A")
    a.box(10,8,16,1,"E"); a.box(11,7,14,1,"L"); badge(a,15,3,f)
    return a.rows()

def main():
    bundles=[]
    for family,title,names,colors,f in FAMILIES:
        folder=ROOT / ("collection-"+family); folder.mkdir(parents=True,exist_ok=True)
        lines=["# "+title+" — original Pawbit collection"]
        for i,name in enumerate(names):
            base=colors[i%4]; accent=["#f1bb8f","#a5dfd1","#e7a5cd","#e9d993"][(i+f)%4]
            sprite=f"skin-{i}.txt"
            (folder/sprite).write_text("\n---\n".join(puff(f,i,p) for p in range(8))+"\n",encoding="utf-8")
            lines.append(f"skin|atelier.{family}.skin{i}|{name}|{base}|{accent}|{i%4}|{sprite}")
        for i in range(4):
            sprite=f"hat-{i}.txt"
            (folder/sprite).write_text(hat(f,i)+"\n",encoding="utf-8")
            lines.append(f"hat|atelier.{family}.hat{i}|{names[i]} · убор|{colors[i]}|#efbb96|{i}|{sprite}")
        for i in range(2):
            lines.append(f"theme|atelier.{family}.theme{i}|{title[:17]} · {i+1}|{colors[i]}|#e5b6eb")
        (folder/"pack.txt").write_text("\n".join(lines)+"\n",encoding="utf-8")
        bundles.append(folder)
    code=["// Generated by scripts/generate-collections.py.", "pub const PACKS: &[(&str, &[(&str, &str)])] = &["]
    for folder in bundles:
        code.append(f'    ("{folder.name}", &[')
        for file in sorted(folder.glob("*.txt")):
            code.append(f'        ("{file.name}", include_str!("../collections/{folder.name}/{file.name}")),')
        code.append("    ]),")
    code.append("];")
    (ROOT.parent/"src"/"bundled.rs").write_text("\n".join(code)+"\n",encoding="utf-8")

if __name__=="__main__": main()

