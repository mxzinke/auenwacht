shader_type spatial;
render_mode unshaded, cull_disabled, depth_draw_never;
global uniform float tageslicht;
global uniform float regen;
global uniform vec2 wind;
global uniform vec3 sonnenlicht;
uniform sampler2D rausch : filter_linear_mipmap, repeat_enable;
// A tall column that is meant to be seen from afar.
uniform float saeule = 0.;
// Steam from a kettle: seen from close by, white, and lit by the lantern over it.
uniform float dampf = 0.;
// Soot: the evening sun does not gild it.
uniform float schwarz = 0.;
// How far the wind carries it, how high it rises in its life, and from how far it is seen.
uniform float zug = 1.;
uniform float hoch = 5.7;
uniform float weit = 150.;
varying vec4 dunst;
varying flat vec3 los;
// Where the light comes from, across the puff, and how much it tells its two sides apart.
varying flat vec3 seite;

void vertex() {
    float a = INSTANCE_CUSTOM.x;
    float alter = INSTANCE_CUSTOM.y;
    los = vec3(fract(float(INSTANCE_ID)*vec2(.618,.382)+a), alter);
    vec2 p = mat2(vec2(cos(a),sin(a)),vec2(-sin(a),cos(a))) * VERTEX.xy;
    vec3 ort=MODEL_MATRIX[3].xyz;
    ort.xz+=wind*zug*(5.6*alter*alter+.75*alter);
    // A storm presses the plume flat.
    ort.y-=hoch*.45*smoothstep(.9,2.4,length(wind))*alter*alter;
    ort.xz+=vec2(sin(ort.y*2.+TIME),cos(ort.y*1.7+TIME))*.19*alter;
    vec3 mitte = (VIEW_MATRIX * vec4(ort,1.)).xyz;
    POSITION = PROJECTION_MATRIX * vec4(mitte + vec3(p * length(MODEL_MATRIX[0].xyz),0.),1.);
    float glut = 1.-smoothstep(.02,.23,alter);
    // Lit from below by the flames it comes from, hardly by embers.
    float schein = max(2.*schwarz-1.,0.)*(1.-smoothstep(.0,.42,alter));
    vec3 nacht = mix(mix(vec3(.036,.054,.076),vec3(.130,.165,.215),saeule),vec3(.195,.096,.050)*(1.+.6*saeule),glut);
    nacht = mix(nacht,vec3(.62,.47,.35),dampf);
    nacht = mix(nacht,nacht*.45,schwarz*(1.-glut));
    vec3 farbe = mix(nacht, COLOR.rgb * .84, tageslicht) + vec3(.62,.19,.035)*pow(schein,2.6)*(1.-.75*tageslicht);
    float abend=(1.-smoothstep(.15,.55,sonnenlicht.y))*tageslicht*(1.-.85*schwarz);
    float gegen=max(dot(sonnenlicht,-INV_VIEW_MATRIX[2].xyz),0.);
    farbe=mix(farbe,vec3(2.16,1.19,.46),abend*(.24+.75*gegen*gegen));
    vec2 l=(VIEW_MATRIX*vec4(sonnenlicht,0.)).xy;
    seite=vec3(dot(l,vec2(cos(a),sin(a))),dot(l,vec2(sin(a),-cos(a))),mix(.25,1.,tageslicht)*(1.-glut)*(1.-.8*dampf)*(1.-.8*regen));
    dunst = vec4(farbe, COLOR.a * (1.+.8*dampf) * mix(.69+.5*saeule,1.+.44*abend+.3*saeule,tageslicht) * smoothstep(mix(4.,.8,dampf),mix(17.,3.,dampf),length(mitte)) * (1.-smoothstep(.63*weit,weit,length(mitte))));
}
void fragment() {
    // Curls inside a torn hull. The older, the more of it has dissolved.
    float zeit = TIME*.03;
    float grob = texture(rausch,UV*.5+los.xy+vec2(0.,zeit)).r;
    float fein = texture(rausch,UV*1.15+los.yx+(grob-.5)*.4-zeit).r;
    float huelle = 1.-smoothstep(.1,1.,length(UV-.5)*2.+(grob-.5)*.75);
    // Over the chimney still one column, torn into threads only higher up.
    float jung = 1.-smoothstep(.0,.35,los.z);
    float dicht = huelle*mix(.42+1.05*(grob*.45+fein*.55),.80+.35*fein,jung*.75);
    float fort = .46*los.z;
    // Every curl has a side in the sun and one in its own shade: a small cloud, no grey rag.
    float hell = smoothstep(-.75,.80,dot((UV-.5)*2.,seite.xy)+(fein-.5)*1.5+(grob-.5)*.6);
    ALBEDO = dunst.rgb*(.80+.36*fein)*mix(vec3(1.),mix(vec3(.60,.66,.80),vec3(1.30,1.20,1.04),hell),seite.z);
    ALPHA = dunst.a * smoothstep(.02+fort,.86+fort*.6,dicht);
}
