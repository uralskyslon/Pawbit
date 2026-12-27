#!/usr/bin/env python3
"""Render a contact sheet from the actual bundled collection sprites."""
from pathlib import Path
import zlib, struct
ROOT=Path(__file__).resolve().parents[1]
FAMILIES=["abyss","orbit","bakery","grove","dune","neon","rime","brass"]
def rgb(s): return tuple(int(s[n:n+2],16) for n in (1,3,5))
def mix(a,b,n,d): return tuple((x*(d-n)+y*n)//d for x,y in zip(a,b))
def chunk(kind,data):
    return struct.pack(">I",len(data))+kind+data+struct.pack(">I",zlib.crc32(kind+data)&0xffffffff)
def main():
    w,h=640,256
    img=[[(22,22,37) for x in range(w)] for y in range(h)]
    for n,f in enumerate(FAMILIES):
        folder=ROOT/"collections"/("collection-"+f)
        line=next(l for l in (folder/"pack.txt").read_text(encoding="utf-8").splitlines() if l.startswith("skin|"))
        _,_,_,base,accent,_,sprite=line.split("|")
        b=rgb(base); a=rgb(accent)
        palette={"B":b,"A":a,"E":mix(b,(17,21,34),3,4),"S":mix(b,(17,21,34),1,3),
                 "L":mix(b,(255,255,255),1,4),"H":mix(b,(255,255,255),1,2)}
        frame=(folder/sprite).read_text(encoding="utf-8").split("---")[0].strip().splitlines()
        ox=(n%4)*160; oy=(n//4)*128
        for y in range(2,126):
            for x in range(2,158):
                img[oy+y][ox+x]=(38,35,58) if (x+y)%8 else (44,40,67)
        for y,row in enumerate(frame):
            for x,c in enumerate(row):
                if c not in palette: continue
                for dy in range(4):
                    for dx in range(4): img[oy+8+y*4+dy][ox+8+x*4+dx]=palette[c]
    raw=b"".join(b"\0"+bytes(v for pixel in row for v in pixel) for row in img)
    data=b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",struct.pack(">IIBBBBB",w,h,8,2,0,0,0))+chunk(b"IDAT",zlib.compress(raw,9))+chunk(b"IEND",b"")
    (ROOT/"assets"/"collection-preview.png").write_bytes(data)
if __name__=="__main__": main()

