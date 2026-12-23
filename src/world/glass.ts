/** Old window glass in lead, with a room behind it. Everything is drawn on
 * the flat pane: the cames, the uneven crown glass that breaks up the
 * reflection, and a box of a room found by parallax (back wall, side wall,
 * floor, beamed ceiling, a table, a curtain). After dark a candle burns on
 * the table, and now and then somebody walks past it. Taverns hold more
 * light, a hearth and guests at the table.
 *
 * Needs uTime, uSun, uSunlight, uMist, uZenith, uNight and uLamplight. */
export const glassPars = `
float gHash(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
// A standing figure, metres, feet at the origin.
float gFigure(vec2 p,float stride){
  float head=length(p-vec2(.02,1.57))-.105;
  vec2 q=p-vec2(0.,1.13);
  float body=length(max(abs(q)-vec2(.16-.06*q.y,.27),0.))-.07;
  float legA=length(max(abs(p-vec2(stride*.12,.42))-vec2(.06,.42),0.))-.02;
  float legB=length(max(abs(p-vec2(-stride*.12,.42))-vec2(.06,.42),0.))-.02;
  return min(min(head,body),min(legA,legB));
}
// A guest seen above the table: head and shoulders.
float gGuest(vec2 p){
  float head=length((p-vec2(0.,.44))*vec2(1.,.85))-.09;
  vec2 q=p-vec2(0.,.06);
  float body=length(max(abs(q)-vec2(.1+.05*clamp(-q.y*4.,0.,1.),.17),0.))-.1;
  float neck=length(max(abs(p-vec2(0.,.33))-vec2(.035,.06),0.));
  return min(min(head,body),neck);
}
vec3 gSky(vec3 r,float seed){
  float up=r.y;
  float az=atan(r.z,r.x);
  // Houses across the lane fill the lower sky, the ground lies below.
  float roof=.1+.07*sin(az*5.+seed*3.)+.05*sin(az*13.+seed)+.03*step(.6,fract(az*4.+seed));
  vec3 sky=mix(uMist,uZenith,pow(clamp(up,0.,1.),.55));
  float sun=max(dot(r,uSun),0.);
  sky+=uSunlight*(.22*pow(sun,10.)+(1.-uNight)*30.*pow(sun,1400.));
  vec3 houses=uMist*.12+uSunlight*.04*(.6+.4*sin(az*31.+seed))*(1.-uNight);
  houses*=1.-.5*step(.82,fract(az*9.+seed*2.))*step(.3,up/max(roof,.01));
  vec3 ground=uSunlight*.07*(1.-uNight)+uMist*.07;
  vec3 c=up>roof?sky:up>0.?houses:ground;
  return mix(c,houses,smoothstep(.03,0.,abs(up-roof))*.4);
}
vec3 gWindow(vec2 lu,vec3 Tg,vec3 Bg,vec3 N,vec3 V,float lively,float seed,float lamp){
  float lt=max(length(Tg),1e-6),lb=max(length(Bg),1e-6);
  float W=lt*.2455,H=lb*.2455;
  vec3 ex=Tg/lt,ey=-Bg/lb,ez=-N;
  vec3 p=vec3((lu.x-.5)*W,(.5-lu.y)*H,0.);
  vec3 d=vec3(dot(V,ex),dot(V,ey),dot(V,ez));
  d.z=max(d.z,.04);
  float h1=gHash(vec2(seed,1.)),h2=gHash(vec2(seed,2.)),h3=gHash(vec2(seed,3.)),h4=gHash(vec2(seed,4.));
  // How much of the pane one pixel covers, in metres. Far off the cames
  // melt into a mid tone and the sheets settle into one calm sheen.
  float px=length(fwidth(p.xy));
  float far=smoothstep(.003,.012,px),distant=smoothstep(.006,.03,px);
  // Lead: diamonds in most windows, bull's-eye roundels in some.
  float lead,knob=0.,cover;
  vec2 tilt;
  if(h4<.8){
    vec2 q=vec2(p.x/.09+p.y/.13,-p.x/.09+p.y/.13);
    vec2 id=floor(q),f=fract(q)-.5;
    float e=(.5-max(abs(f.x),abs(f.y)))*.075;
    float w=fwidth(e)+1e-6;
    lead=1.-smoothstep(.0035-w,.0035+w,e);
    cover=.18;
    tilt=(vec2(gHash(id+seed),gHash(id.yx+seed*1.7))-.5)*vec2(.1,.14)+f*.06;
  } else {
    vec2 s=vec2(.075,.1299);
    vec2 a=mod(p.xy,s)-s*.5,b=mod(p.xy-s*.5,s)-s*.5;
    vec2 c=dot(a,a)<dot(b,b)?a:b;
    vec2 id=floor((p.xy-c)*27.+.5);
    float r=length(c);
    float w=fwidth(r)+1e-6;
    // a thin came round each roundel; the little gaps between are glass too
    lead=1.-smoothstep(.0026-w,.0026+w,abs(r-.0352));
    cover=.24;
    float gap=step(.0375,r);
    tilt=normalize(c+1e-5)*(.1*exp(-r*120.)+.025*sin(r*260.))*(1.-gap)+(vec2(gHash(id),gHash(id+3.))-.5)*vec2(.08,.12);
    knob=(1.-smoothstep(.005,.01,r))*.7;
  }
  tilt+=.03*vec2(sin(p.y*23.+seed*9.+p.x*7.),sin(p.x*19.-seed*5.+p.y*11.));
  // The whole casement is a little bowed, so the sheen runs across it.
  tilt=tilt*(1.-.8*far)+vec2(p.x/W,p.y/H)*.16+vec2(0.,.08);
  lead=mix(lead,cover,far);
  vec3 n=normalize(N+ex*tilt.x+ey*tilt.y);
  float cosv=clamp(dot(-V,n),0.,1.);
  float F=max(.09+.91*pow(1.-cosv,4.),mix(.14,.32,distant));
  vec3 r=(vec4(reflect(V,n),0.)*viewMatrix).xyz;
  vec3 env=gSky(r,seed)*1.6;
  // Glass always holds a little of the sky, even when it mirrors the lane.
  vec3 cool=mix(uMist,uZenith,.55)*(1.-.85*uNight);
  env=mix(env,max(env,cool),.5+.5*distant);
  // Sun on the glass: every little sheet catches it at its own angle.
  vec3 L=(viewMatrix*vec4(uSun,0.)).xyz;
  float glint=pow(max(dot(n,normalize(L-V)),0.),120.)*(1.-uNight)*(1.-.7*far);
  // The room behind the glass.
  float RW=2.6+1.4*h1,RD=2.4+1.6*h2,ox=(h3-.5)*1.1;
  float floorY=-(H*.5+.92),ceilY=floorY+2.4;
  vec3 o=p+vec3(0.,0.,.1);
  float tx=((d.x>0.?ox+RW*.5:ox-RW*.5)-o.x)/(abs(d.x)<1e-4?1e-4:d.x);
  float ty=((d.y>0.?ceilY:floorY)-o.y)/(abs(d.y)<1e-4?1e-4:d.y);
  float tz=(RD-o.z)/d.z;
  float t=min(tx,min(ty,tz));
  vec3 h=o+d*t;
  vec3 plaster=vec3(.46,.37,.27)*(.85+.3*gHash(vec2(seed,8.)));
  vec3 alb,nn;
  if(t==tz){
    alb=plaster*(.88+.12*sin(h.x*2.3+seed*4.)*sin(h.y*3.1));
    // a dark shelf or a hanging cloth on the back wall
    float shelf=step(abs(h.y-floorY-1.55),.03)*step(abs(h.x-ox+.4*h1),.6);
    alb=mix(alb,vec3(.12,.08,.05),shelf);
    nn=vec3(0.,0.,-1.);
  } else if(t==tx){
    alb=plaster*.92;
    nn=vec3(-sign(d.x),0.,0.);
  } else if(d.y<0.){
    alb=vec3(.2,.14,.09)*(.75+.25*step(.5,fract(h.x*3.5+.2*step(.5,fract(h.z*.7)))));
    nn=vec3(0.,1.,0.);
  } else {
    alb=plaster*.85;
    alb=mix(alb,vec3(.1,.07,.04),step(.7,fract(h.z*1.4+seed)));
    nn=vec3(0.,-1.,0.);
  }
  // A table in the middle of the room, seen from above or across.
  float zt=RD*.55,top=floorY+.76,cx=ox+(h1-.5)*.8;
  float occluded=0.;
  if(d.y<0.){
    float tt=(top-o.y)/d.y;
    vec3 q=o+d*tt;
    if(tt<t && abs(q.x-cx)<.6 && abs(q.z-zt)<.36){t=tt;h=q;alb=vec3(.16,.1,.06)*(.85+.15*sin(q.x*40.));nn=vec3(0.,1.,0.);}
  }
  float ta=(zt-.36-o.z)/d.z;
  vec3 qa=o+d*ta;
  if(ta<t && abs(qa.x-cx)<.6 && qa.y<top && qa.y>top-.1){t=ta;h=qa;alb=vec3(.1,.065,.04);nn=vec3(0.,0.,-1.);}
  if(ta<t && abs(abs(qa.x-cx)-.52)<.04 && qa.y<top && qa.y>floorY){t=ta;h=qa;alb=vec3(.08,.05,.03);nn=vec3(0.,0.,-1.);}
  // Light in the room.
  float on=max(step(.22,gHash(vec2(seed,9.))),step(.5,lively))*smoothstep(0.,.45,lamp);
  float flick=.8+.13*sin(uTime*9.3+seed*20.)+.07*sin(uTime*23.1+seed*7.);
  vec3 cpos=vec3(cx+.15,top+.16,zt);
  vec3 toC=cpos-h;
  float dc=dot(toC,toC);
  vec3 warm=vec3(1.,.5,.17);
  // Daylight enters through this very window: bright near the sill, dim at
  // the back. Where the sun stands in front of the house it lays a patch.
  vec3 light=(uMist*.2+uSunlight*.05)*vec3(1.,.92,.8)*(1.-uNight)*(1./(1.+h.z*1.5));
  vec3 Ls=vec3(dot(L,ex),dot(L,ey),dot(L,ez));
  if(Ls.z<-.05){
    vec2 back=h.xy-Ls.xy*(h.z/Ls.z);
    float inPane=step(abs(back.x),W*.5)*step(abs(back.y),H*.5);
    light+=uSunlight*1.4*inPane*(1.-uNight)*max(0.,dot(nn,Ls));
  }
  light+=warm*on*flick*(1.3+1.6*lively)*max(.15,dot(nn,toC*inversesqrt(dc+1e-4)))/(.05+dc);
  // The whole room glows: hearth, rushlights, light off the walls.
  light+=warm*on*(2.1+.9*lively)/(1.+.25*h.z)+vec3(.006,.008,.014)*uNight;
  if(lively>.5){
    // the hearth at the side wall
    vec3 fire=vec3(ox-RW*.5+.2,floorY+.3,RD*.7)-h;
    float df=dot(fire,fire);
    light+=vec3(1.,.36,.09)*on*(.8+.2*sin(uTime*4.1)+.1*sin(uTime*11.7))*1.3/(.25+df);
  }
  vec3 inside=alb*light;
  // Guests at the table, lit by the candle.
  if(lively>.5){
    for(int i=0;i<3;i++){
      float fi=float(i);
      float tg=(zt+.42-o.z)/d.z;
      vec3 q=o+d*tg;
      vec2 at=vec2(q.x-(cx-.45+fi*.45),q.y-top+.05*sin(uTime*1.3+fi*2.+seed));
      if(tg<t && gGuest(at)<0.){
        t=tg;
        vec3 toG=cpos-q;
        // dark against the room, a warm edge where the candle reaches
        float rim=smoothstep(-.04,0.,gGuest(at))*.8+.2;
        inside=vec3(.2,.11,.07)*(.02+on*flick*rim*.22/(.25+dot(toG,toG)));
      }
    }
  }
  // Somebody passes between the candle and the window.
  for(int i=0;i<2;i++){
    float fi=float(i);
    if(fi>lively+.5)break;
    float period=17.+9.*gHash(vec2(seed,5.+fi));
    float phase=fract((uTime+seed*61.+fi*7.)/period)*period;
    float walk=(phase/4.2)*2.-1.;
    float zp=RD*(.3+.12*fi);
    float tp=(zp-o.z)/d.z;
    vec3 q=o+d*tp;
    float side=gHash(vec2(seed,6.+fi))<.5?1.:-1.;
    float x=ox+side*walk*(RW*.5+.3);
    float stride=sin(phase*7.);
    if(abs(walk)<1. && tp<t && gFigure(vec2((q.x-x)*side,q.y-floorY-.02*abs(stride)),stride)<0.){
      t=tp;
      inside=vec3(.03,.025,.02)*(.2+on*.4)+light*.04;
    }
  }
  // A curtain hangs just behind the glass in many houses.
  if(h4>.55){
    float cw=W*(.09+.1*h2);
    float edge=W*.5-abs(p.x);
    if(edge<cw){
      vec3 cloth=h3<.4?vec3(.42,.12,.07):h3<.7?vec3(.5,.44,.3):vec3(.16,.22,.3);
      float fold=.8+.2*sin(p.x*70.+sin(p.y*5.+h1*6.)*1.5);
      inside=cloth*fold*(light*.35+warm*on*flick*(.55+.6*lively));
    }
  }
  // The flame itself.
  vec3 ray=cpos-o;
  float along=dot(ray,d);
  float miss=length(ray-d*along);
  if(along<t+.05)inside+=warm*on*flick*10.*exp(-miss*miss*2600.);
  vec3 tint=vec3(.83,.9,.85);
  float edge=min(min(lu.x,1.-lu.x)*W,min(lu.y,1.-lu.y)*H);
  float grime=1.-smoothstep(0.,.06,edge);
  vec3 c=inside*tint*(1.-F)*(1.-.35*grime)+env*F*(1.-.2*grime)+uSunlight*glint*.4;
  vec3 came=vec3(.018,.018,.02)*(uMist+uSunlight*.3*(1.-uNight))+uSunlight*.08*pow(max(dot(N,normalize(L-V)),0.),24.)*(1.-uNight);
  c*=1.-.45*knob;
  return mix(c,came,lead);
}
`
