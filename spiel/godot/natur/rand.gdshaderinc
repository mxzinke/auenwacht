// The edge of a leaf fades over the samples of a pixel instead of flickering in and out. Write ALPHA first.
// Godot's depth pass takes a pixel as whole from 0.99 on, but 0.99 covers only three of four samples: through the fourth one saw black.
// So whatever is nearly whole becomes whole: where the edge lies may differ from pixel to pixel. The first lines are Godot's own reckoning.
float blattrand(float a,float kante,vec2 stelle) {
    vec2 x=dFdx(stelle), y=dFdy(stelle);
    a*=1.+.25*max(0.,.5*log2(max(dot(x,x),dot(y,y))));
    float w=max(fwidth(a),.0001);
    return a-kante>.3*w ? min(kante,a-.55*w) : kante;
}
#define BLATTRAND(SCHWELLE,BREITE,STELLE) { vec2 s_=STELLE; ALPHA_SCISSOR_THRESHOLD=SCHWELLE; ALPHA_ANTIALIASING_EDGE=blattrand(ALPHA,SCHWELLE+BREITE,s_)-SCHWELLE; ALPHA_TEXTURE_COORDINATE=s_; }
