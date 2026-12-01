"""Render the authored call-panel concept, never the running Windows UI.

Uses installed Pillow and the system Segoe variable font. No downloads, audio,
clipboard, capture, browser or native window creation. PNGs are static fixtures.
"""
from pathlib import Path
import argparse, hashlib, json
from PIL import Image, ImageDraw, ImageFilter, ImageFont

REPO = Path(__file__).resolve().parents[1]
TOKENS = REPO / 'docs/design/call-capsule23/tokens.json'
FONT = Path('C:/Windows/Fonts/SegUIVar.ttf')
S = 3

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output-dir', type=Path, default=REPO/'docs/design/call-capsule23/rendered')
    args = parser.parse_args()
    args.output_dir.mkdir(parents=True, exist_ok=True)
    data = json.loads(TOKENS.read_text(encoding='utf-8'))
    c, fixture = data['colors'], data['fixture']
    font_cache = {}
    def font(size, weight=400):
        key = (size,weight)
        if key not in font_cache:
            value = ImageFont.truetype(str(FONT), round(size*S))
            value.set_variation_by_axes([weight,10])
            font_cache[key] = value
        return font_cache[key]
    def make(compact=False):
        im = Image.new('RGBA',(1200*S,820*S),'#E0E4E9')
        draw=ImageDraw.Draw(im)
        def rect(box, fill, radius=0, outline=None, width=1):
            draw.rounded_rectangle(tuple(round(v*S) for v in box),round(radius*S),fill,outline,round(width*S))
        def line(points,fill,width=1):draw.line([(round(x*S),round(y*S)) for x,y in points],fill,round(width*S))
        def text(value,x,y,size,fill,weight=400):
            draw.text((round(x*S),round(y*S)),value,font=font(size,weight),fill=fill,anchor='lt')
        def center(value,cx,y,size,fill,weight=400):
            f=font(size,weight);w=draw.textlength(value,font=f)/S;text(value,cx-w/2,y,size,fill,weight)
        def paragraph(value,x,y,maxwidth,size,fill,step=24):
            result=[];row=''
            for word in value.split():
                candidate=(row+' '+word).strip()
                if draw.textlength(candidate,font=font(size))/S>maxwidth and row:
                    result.append(row);row=word
                else:row=candidate
            if row:result.append(row)
            for i,row in enumerate(result):text(row,x,y+i*step,size,fill)
            return y+max(0,len(result)-1)*step+size+4
        center('Assistente call, più vicino alla notch.',600,48,24,'#27323E',600)
        center('Proposta grafica · contenuti di esempio',600,86,14,'#526172')
        p=1.4;x=208;y=150;w=560*p;h=(56 if compact else 360)*p
        if compact:y=300
        shadow=Image.new('RGBA',im.size,(0,0,0,0));sd=ImageDraw.Draw(shadow)
        sd.rounded_rectangle(tuple(round(v*S) for v in (x,y+16,w+x,y+h+16)),round(28*p*S),(25,37,52,48))
        im.alpha_composite(shadow.filter(ImageFilter.GaussianBlur(19*S)));draw=ImageDraw.Draw(im)
        def R(a,b,d,e,fill,r=0,outline=None,width=1):rect((x+a*p,y+b*p,x+d*p,y+e*p),fill,r*p,outline,width*p)
        def T(value,a,b,size,fill,weight=400):text(value,x+a*p,y+b*p,size*p,fill,weight)
        def L(points,fill,width=1):line([(x+a*p,y+b*p) for a,b in points],fill,width*p)
        R(0,0,560,56 if compact else 360,c['body'],28,'#49515B',.65)
        R(265,7,295,10,'#4A4E54',1.5)
        T('Call' if compact else fixture['title'],24,20,14,c['text'],600)
        sx=76 if compact else 168
        draw.ellipse(tuple(round(v*S) for v in (x+sx*p,y+25*p,x+(sx+7)*p,y+32*p)),fill=c['listening'])
        T('Ascolto',sx+14,20,13,c['secondary'])
        lx=157 if compact else 250
        R(lx,16,lx+50,40,c['surface'],7);T(fixture['language'],lx+9,21,12,c['accent'],600)
        def ellipsis(cx):
            for dx in [-5,0,5]:
                draw.ellipse(tuple(round(v*S) for v in (x+(cx+dx-1)*p,y+27*p,x+(cx+dx+1)*p,y+29*p)),fill=c['secondary'])
        if compact:
            R(324,14,413,42,c['accent'],14);T('Rispondi',341,20,12,c['onAccent'],600)
            R(421,14,472,42,c['surface'],14,c['border']);T('Stop',433,20,12,c['text'])
            ellipsis(494);L([(517,24),(522,29),(527,24)],c['secondary'],1.4)
        else:
            ellipsis(452);L([(480,31),(485,26),(490,31)],c['secondary'],1.4)
            L([(519,24),(527,32)],c['secondary'],1.4);L([(527,24),(519,32)],c['secondary'],1.4)
            T('Trascrizione',24,68,12,c['secondary'],500)
            question_bottom=paragraph(fixture['question'],x+24*p,y+92*p,512*p,17*p,c['transcript'],25*p)
            L([(24,150),(536,150)],'#30353D',.65)
            T('Risposta suggerita',24,163,12,c['accent'],500)
            answer_bottom=paragraph(fixture['answer'],x+24*p,y+187*p,512*p,16*p,c['text'],24*p)
            assert question_bottom<=y+146*p,'Question overflows concept section'
            assert answer_bottom<=y+285*p,'Answer overflows concept section'
            R(24,304,140,344,c['surface'],20,c['border'],.8);R(41,320,48,327,c['text'],1);T('Stop',59,315,14,c['text'])
            R(328,304,536,344,c['accent'],20);T('Rispondi',346,315,14,c['onAccent'],600)
            R(436,314,521,335,c['accent'],5,'#72899B',.8);T('Ctrl+Caps',446,319,11,'#293641',500)
            L([(540,347),(548,339)],'#59616D',.9);L([(545,347),(548,344)],'#59616D',.9)
        caption='Vista compatta manuale: lingua, Rispondi e Stop sempre visibili.' if compact else 'Una superficie grafite · due sezioni di testo · comandi stabili'
        center(caption,600,744,14,'#526172')
        center('Concept, non schermata dell’app in esecuzione. Nessun audio o invio AI.',600,773,12,'#526172')
        return im.convert('RGB').resize((1200,820),Image.Resampling.LANCZOS)
    outputs=[]
    for compact,name in [(False,'call-capsule23.png'),(True,'call-capsule23-compact.png')]:
        image=make(compact);destination=args.output_dir/name;image.save(destination,optimize=True)
        outputs.append({'file':name,'width':image.width,'height':image.height,'bytes':destination.stat().st_size,'sha256':hashlib.sha256(destination.read_bytes()).hexdigest()})
    report={'status':'concept-only-not-installed','desktopUsed':False,'nativeAppRendered':False,'browserUsed':False,'audioOpened':False,'networkUsed':False,'renderer':'Pillow; authored layout, not a screenshot','font':'System SegUIVar.ttf; weight/optical axes, no redistributed font','sourceTokensSha256':hashlib.sha256(TOKENS.read_bytes()).hexdigest(),'outputs':outputs}
    (args.output_dir/'MANIFEST.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
    print(json.dumps(report))

if __name__=='__main__':main()
