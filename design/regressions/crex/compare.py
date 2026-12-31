from PIL import Image,ImageDraw,ImageFont,ImageChops
from pathlib import Path
import csv,os,subprocess,tempfile
from zipfile import ZipFile
b=Path('dev/crex')
out=Path('design/regressions/crex')
runs=['defective','final']
for run in runs:
    with ZipFile(out/(run+'.zip')) as z,tempfile.TemporaryDirectory() as d:
        assert not z.testzip()
        def git(*args,data=None):
            return subprocess.check_output(['git',*args],input=data,env=dict(os.environ,GIT_INDEX_FILE=d+'/index'))
        git('read-tree',z.read(f'dev/crex/{run}/revision').decode())
        git('apply','--cached',data=z.read(f'dev/crex/{run}/source.patch'))
        if run=='defective':
            old=git('write-tree').strip().decode()
        else:
            (out/'crex.patch').write_bytes(git('diff','--cached','--binary',old))
            git('apply','--cached',data=(out/'guide.patch').read_bytes())
            git('diff','--exit-code','--','crates/crake/src','CHANGELOG.md','assets/icons','design/DESIGN.md','.practices/contracts-baseline')
        git('apply','--cached',data=z.read(f'dev/crex/{run}/capture.patch'))
font=ImageFont.truetype('/System/Library/Fonts/Helvetica.ttc',21)
rows=[]
for theme in ['light','dark']:
    dark=theme=='dark'
    bg='#1e2022' if dark else 'white'
    fg='white' if dark else '#1a1c1e'
    def pair(file,box,zoom):
        x,y,w,h=box
        imgs=[]
        for run in runs:
            im=Image.open(b/run/file).convert('RGB')
            crop=im.crop((x,y,x+w,y+h))
            imgs.append(crop.resize((w*zoom,h*zoom),Image.Resampling.NEAREST))
        return imgs
    for group,items in [
        ('legend',[('Last hour','panel',(619,169,30,44),12)]),
        ('icons',[
          ('Tray decision','panel',(43,712,67,48),5),
          ('Log filter','log',(931,171,47,45),5),
          ('Log decision','log',(171,671,54,46),5),
          ('Log illustration','log',(395,745,54,49),5),
          ('Traffic graph','traffic',(1198,186,34,41),5),
          ('Traffic legend','traffic',(1687,799,33,38),5),
          ('Tunnel legend','detail',(48,812,43,47),5),
          ('Learned host','detail',(70,1102,48,48),5),
          ('Connected','tunnels',(1710,363,46,49),5),
          ('Learning','settings',(46,508,51,48),5),
          ('About','about',(774,334,55,55),5)]),
        ('plots',[
          ('Last hour','panel',(800,201,60,106),3),
          ('Merged','merged',(810,199,62,108),3),
          ('Traffic','traffic',(717,837,59,137),3),
          ('Tunnel','detail',(1556,592,94,158),3),
          ('Log','log',(1861,360,61,154),3)]),
        ('motion',[(f'Sample {i}','animate',(821,202,60,106),3) for i in [0,2,5,15]])]:
        width=180+2*max(box[2]*z+40 for _,_,box,z in items)
        height=60+sum(box[3]*z+24 for _,_,box,z in items)
        board=Image.new('RGB',(width,height),bg)
        draw=ImageDraw.Draw(board)
        centers=[180+(width-180)*s//4 for s in [1,3]]
        for label,x in zip(['Before','After'],centers):draw.text((x,30),label,font=font,fill=fg,anchor='mm')
        y=60
        for label,key,box,z in items:
            fn=f'{key}-{theme}'+(f'-{label.split()[1]}' if group=='motion' else '')+'.png'
            a,c=pair(fn,box,z)
            draw.line((0,y,width,y),fill='#777')
            draw.text((12,y+12+a.height//2),label,font=font,fill=fg,anchor='lm')
            for x,im in zip(centers,[a,c]):board.paste(im,(x-im.width//2,y+12))
            y+=a.height+24
        board.save(out/f'{group}-{theme}.png')
    for run in runs:
        for key in ['panel','merged','animate']:
            im=Image.open(b/run/f'{key}-{theme}.png').convert('RGB')
            def measure(box):
                r,g,_=im.crop(box).split()
                mask=ImageChops.subtract(g,r).point(lambda k:255 if k>=32 else 0)
                l,t,x,y=mask.getbbox()
                return (l+box[0],x-l,y-t,box[1]+y)
            a=measure((619,169,634,213))
            c=measure((634,169,649,213))
            result=[a[1],c[1],a[2],c[2],c[0]-a[0]-a[1],c[3]-a[3]]
            print(theme,run,key,result)
            if run=='final':assert result==[6,6,22,16,4,0]
            rows.append([theme,run,key,*result])
with (out/'measurements.csv').open('w') as f:
    w=csv.writer(f,lineterminator='\n')
    w.writerow(['theme','build','window','left width','right width','left height','right height','gap','bottom delta'])
    w.writerows(rows)
