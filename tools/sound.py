"""Synthesises the small sound set: python3 tools/sound.py"""
import numpy as np, wave, os
SR=32000; A=os.path.join(os.path.dirname(os.path.abspath(__file__)),'../assets/audio/'); rng=np.random.default_rng(3)
def save(n,x,g=.8):
    x=np.asarray(x); x=x/max(1e-6,abs(x).max())*g; w=wave.open(A+n+'.wav','wb'); w.setnchannels(1); w.setsampwidth(2); w.setframerate(SR); w.writeframes((x*32767).astype('<i2').tobytes()); w.close()
T=lambda s:np.arange(int(SR*s))/SR
def lp(x,f):
    X=np.fft.rfft(x); q=np.fft.rfftfreq(len(x),1/SR); return np.fft.irfft(X/(1+(q/f)**4),len(x))
def bp(x,a,b): return lp(x,b)-lp(x,a)
noise=lambda s:rng.standard_normal(int(SR*s))
def loop(x,f=1.0):
    n=int(SR*f); k=np.linspace(0,1,n); x[:n]=x[:n]*k**.5+x[-n:]*(1-k)**.5; return x[:-n]
def drum(s=1.4,f=62,d=4.5): t=T(s); return np.sin(2*np.pi*(f*t+ (28/18)*(1-np.exp(-18*t))))*np.exp(-d*t)+.25*lp(noise(s),900)*np.exp(-30*t)
def fiddle(notes,s0=1.1):
    out=[]
    for f,d in notes:
        t=T(d*s0); v=1+.006*np.sin(2*np.pi*5.4*t)*np.clip(t*2,0,1); ph=2*np.pi*np.cumsum(f*v)/SR
        x=sum(np.sin(ph*k)/k**1.15*(1.7 if k in(3,4,5) else 1) for k in range(1,16)); x+=.5*sum(np.sin(ph*k*1.498+.3)/k**1.6 for k in range(1,8))*.35
        e=np.clip(t/.16,0,1)*np.clip((t[-1]-t)/.22,0,1); out.append((x+.12*bp(noise(d*s0)[:len(t)],1500,4000))*e)
    return np.concatenate(out)
def verb(x,m=.35,s=2.2):
    ir=noise(s)*np.exp(-3.2*T(s)); n=len(x)+len(ir); w=np.fft.irfft(np.fft.rfft(x,n)*np.fft.rfft(lp(ir,2600),n),n); w/=abs(w).max(); y=np.zeros(n); y[:len(x)]=x/abs(x).max(); return y+m*w
def seq(s,ev):
    o=np.zeros(int(SR*s))
    for at,x,g in ev:
        i=int(at*SR); x=x[:len(o)-i]; o[i:i+len(x)]+=x*g
    return o
t=T(11); w=lp(noise(11),420)*(1+.6*np.sin(2*np.pi*.17*t)+.35*np.sin(2*np.pi*.31*t+1))+.35*bp(noise(11),700,1500)*(1+np.sin(2*np.pi*.11*t)); save('wind',loop(w),.4)
save('drum',verb(drum(),.25,1.2)); hoof=lambda:lp(noise(.12),1400)*np.exp(-45*T(.12))
save('hooves',seq(6.4,[(b*.8+o,hoof(),g*rng.uniform(.8,1)) for b in range(8) for o,g in((0,1),(.14,.6),(.3,.9),(.44,.5))]),.45)
bell=lambda f,s=1.8:sum(np.sin(2*np.pi*f*m*T(s))*np.exp(-d*T(s))*g for m,d,g in((1,2.2,1),(2.76,4,.5),(5.4,7,.25)))
save('bells',verb(seq(7,[(i*.62+rng.uniform(0,.2),bell(rng.choice([720,860,980,1180])),rng.uniform(.3,1)) for i in range(9)]),.3),.4)
save('march',seq(6.4,[(i*.8,drum(.5,54,9),1) for i in range(8)]+[(i*.8,lp(noise(.2),2200)*np.exp(-24*T(.2)),.5) for i in range(8)]+[(3.2,bell(410,2.5),.35)]),.6)
n=dict(D=146.8,F=174.6,G=196,A=220,C=261.6,d=293.7,f=349.2,g=392)
mel=lambda q,s0=1.1:verb(fiddle([(n[c],l) for c,l in q],s0),.5,2.6)
save('fiddle',mel([('D',1),('A',2),('G',.7),('A',.7),('C',1),('A',1.6),('G',.8),('F',.8),('D',2.4)]),.5)
save('fiddle_full',(lambda a,b:np.pad(a,(0,max(0,len(b)-len(a))))+.6*np.pad(b,(0,max(0,len(a)-len(b)))))(mel([('D',1),('A',2),('C',.7),('d',1.4),('f',1),('d',1),('C',.7),('A',1.4),('G',.8),('A',2.6)]),mel([('D',4),('F',3),('G',3),('D',4)])),.6)
save('motif',mel([('D',.8),('A',1.8)]),.45)
v=T(8); song=np.concatenate([fiddle([(n[c]*1.0,l)],1.2) for c,l in(('A',1.6),('C',1),('A',.8),('G',1.6),('F',.8),('D',2))]); save('song',verb(lp(song,900),.6,2.8),.4)
save('argue',seq(4.5,[(rng.uniform(0,3),bp(noise(.35),180,rng.uniform(500,900))*np.hanning(int(SR*.35)),rng.uniform(.4,1)) for _ in range(34)]+[(3.4,bell(1500,.7),.9)]),.35)
t=T(2.6); fr=300+230*np.sin(np.pi*np.clip(t/2.6,0,1))**.6; ph=2*np.pi*np.cumsum(fr)/SR; howl=(np.sin(ph)+.35*np.sin(2*ph)+.12*np.sin(3*ph))*np.sin(np.pi*t/2.6)**.7; save('wolf',verb(howl,.9,3),.35)
save('bow',(lambda t:np.sin(2*np.pi*(190*t-120*t*t))*np.exp(-16*t)+.4*bp(noise(.3),1500,5000)*np.exp(-22*t))(T(.3)),.35)
save('swing',bp(noise(.28),700,3200)*np.hanning(int(SR*.28)),.35); save('hit',drum(.3,95,16)+.6*lp(noise(.3),1800)*np.exp(-34*T(.3)),.6)
save('hurt',drum(.4,70,10),.6); save('pick',seq(.5,[(0,bell(880,.4),1),(.09,bell(1320,.4),.8)]),.25); save('tap',lp(noise(.06),2400)*np.exp(-70*T(.06)),.25)
save('done',verb(seq(1.4,[(0,bell(587,1.2),1),(.16,bell(880,1.2),.9)]),.3,1),.3); save('caught',verb(seq(1.2,[(0,drum(.6,80,8),1),(.14,drum(.6,64,8),1)]),.3,1),.6)
save('crackle',loop(seq(5,[(rng.uniform(0,4.9),bp(noise(.03),900,6000)*np.exp(-120*T(.03)),rng.uniform(.1,1)) for _ in range(90)])+.12*lp(noise(5),240)),.3)
