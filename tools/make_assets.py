#!/usr/bin/env python3
"""Deterministic print.png + demo.gif (PIL only), reflecting the dark UI."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACCENT="#34d399"; TITLE="Sailing Race Planner"; N="1775"; HERO="sail"
STATS=[('Course', 'triangle'), ('Wind', '12 kn'), ('Favoured end', 'pin')]
def rgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
A=rgb(ACCENT); BG=(7,11,20); CARD=(16,23,38); TXT=(238,242,247); MUT=(168,179,197)
def font(s,bold=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p,s) if os.path.exists(p) else ImageFont.load_default()
def frame(t=1.0):
    W,H=1200,750; im=Image.new("RGB",(W,H),BG); d=ImageDraw.Draw(im,"RGBA")
    for i in range(24): d.ellipse([W-430+i*7,-270+i*5,W+90-i*2,230-i*2],fill=A+(7,))
    d.rounded_rectangle([46,42,W-46,H-42],34,fill=CARD+(238,),outline=A+(130,),width=2)
    d.text((86,76),f"ARA {N}",font=font(26,True),fill=A)
    words=TITLE.split(); line=""
    # shrink title to fit
    fs=50
    while d.textlength(TITLE,font=font(fs,True))>760 and fs>30: fs-=2
    d.text((86,112),TITLE,font=font(fs,True),fill=TXT)
    d.text((86,178),"sailing starts, wind shifts and mark roundings planner",font=font(23),fill=MUT)
    for i,lab in enumerate(["EN","PT","ES"]):
        x=W-332+i*78; d.rounded_rectangle([x,76,x+62,116],20,fill=A+(255,) if i==0 else (30,38,56,255))
        d.text((x+15,85),lab,font=font(20,True),fill=(8,16,24) if i==0 else TXT)
    x0,y0,x1,y1=86,238,W-86,545; cx,cy=(x0+x1)//2,(y0+y1)//2
    if HERO=="dartboard":
        r=int(145*t)
        for k in range(20):
            d.pieslice([cx-r,cy-r,cx+r,cy+r],k*18,(k+1)*18,fill=(17,17,17) if k%2 else (232,227,213))
        d.ellipse([cx-r*0.62,cy-r*0.62,cx+r*0.62,cy+r*0.62],outline=A,width=16)
        d.ellipse([cx-r*0.34,cy-r*0.34,cx+r*0.34,cy+r*0.34],outline=(220,38,38),width=14)
        d.ellipse([cx-26,cy-26,cx+26,cy+26],fill=(220,38,38),outline=(22,163,74),width=10)
    elif HERO=="table":
        d.rounded_rectangle([x0+40,y0+10,x1-40,y1-10],90,fill=(5,46,22),outline=(91,52,19),width=26)
        d.rounded_rectangle([x0+80,y0+45,x1-80,y1-45],60,fill=(21,128,61))
        for px,py in [(x0+70,y0+35),(x1-70,y0+35),(x0+70,y1-35),(x1-70,y1-35),(cx,y0+30),(cx,y1-30)]:
            d.ellipse([px-24,py-24,px+24,py+24],fill=(2,6,23))
        for fx,fy,c in [(.38,.45,(220,38,38)),(.68,.35,(17,24,39)),(.25,.7,(248,250,252)),(.55,.62,A)]:
            px,py=x0+(x1-x0)*fx*t+ (1-t)*cx, y0+(y1-y0)*fy
            d.ellipse([px-19,py-19,px+19,py+19],fill=c)
    elif HERO=="lane":
        d.polygon([(cx-150,y0),(cx+150,y0),(x1-30,y1),(x0+30,y1)],fill=(180,83,9))
        for i in range(7):
            y=y0+30+i*40*t; w=8+i*5; d.rounded_rectangle([cx-w,y,cx+w,y+18],8,fill=A)
        for row,cnt in enumerate([4,3,2,1]):
            for j in range(cnt):
                px=cx+(j-(cnt-1)/2)*56; py=y0+18+row*34
                d.rounded_rectangle([px-13,py,px+13,py+34],12,fill=(248,250,252))
                d.rectangle([px-13,py+7,px+13,py+13],fill=(225,29,72))
    elif HERO=="lake":
        pts=[]
        for i in range(40):
            ang=i/40*2*math.pi; rr=1+0.16*math.sin(3*ang+1)
            pts.append((cx+math.cos(ang)*400*rr*t,cy+math.sin(ang)*128*rr))
        d.polygon(pts,fill=(21,94,117),outline=A,width=4)
        for fx,fy in [(.3,.35),(.68,.62),(.48,.78)]:
            px,py=x0+(x1-x0)*fx,y0+(y1-y0)*fy
            d.ellipse([px-11,py-11,px+11,py+11],fill=A,outline=(255,255,255),width=3)
    else:
        pts=[(cx,y0+8),(x0+120,y1-12),(x1-120,y1-12)]
        d.polygon(pts,fill=A+(36,),outline=A,width=5)
        for px,py in pts: d.ellipse([px-13,py-13,px+13,py+13],fill=(245,158,11),outline=(255,255,255),width=3)
        bx=cx-160+320*t; by=y1-60-120*t
        d.polygon([(bx,by-46),(bx,by+18),(bx+42,by+18)],fill=(248,250,252))
        d.line([bx-30,by+24,bx+48,by+24],fill=A,width=7)
    for i,(lab,val) in enumerate(STATS):
        x=86+i*348; d.rounded_rectangle([x,600,x+316,686],20,fill=(11,18,32),outline=(51,65,85))
        d.text((x+22,614),lab,font=font(19),fill=MUT); d.text((x+22,640),val,font=font(31,True),fill=TXT)
    return im
if __name__=="__main__":
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(1.0).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(0.15+0.85*i/11) for i in range(12)]+[frame(1.0)]*4
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets ok")
