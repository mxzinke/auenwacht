shader_type spatial;
render_mode cull_disabled;
instance uniform float fortschritt = 1.0;
instance uniform float licht : instance_index(2) = 0.0;
varying flat float los;

void vertex() {
    if (UV2.x > fortschritt + 0.0005) VERTEX = vec3(0.);
    los = UV2.y < 0. ? -1. : fract(UV2.y + dot(MODEL_MATRIX[3].xz, vec2(.231,.413)));
}

void fragment() {
    float himmel = smoothstep(-.2,.75,(mat3(INV_VIEW_MATRIX) * reflect(-VIEW,NORMAL)).y);
    ALBEDO = mix(vec3(.025,.045,.062),vec3(.075,.15,.21),himmel);
    ALBEDO *= 1.-.84*licht;
    ROUGHNESS = .25;
    SPECULAR = .54;
    float t = TIME + los*72.;
    float flackern = 1.+.045*sin(t*9.3)+.038*sin(t*17.1)+.055*sin(t*4.86);
    if (los < 0.) {
        EMISSION = vec3(7.5,2.18,.18)*licht*flackern;
    } else {
        vec2 gitter = vec2(UV.x*4.+UV.y*2.8,UV.x*4.-UV.y*2.8);
        vec2 pixel = max(fwidth(gitter),vec2(.0001));
        vec2 steg = abs(fract(gitter+.5)-.5);
        vec2 linie = (1.-smoothstep(vec2(.013),.018+pixel,steg))*(1.-smoothstep(vec2(.045),vec2(.26),pixel));
        float blei = max(linie.x,linie.y);
        ALBEDO = mix(ALBEDO,vec3(.014,.012,.019),blei);
        ROUGHNESS += .48*blei;
        // Lit curtains, a candle and an occasional passing silhouette.
        vec2 p = UV - vec2(.54*(los-.5),-.29+.27*fract(7.31*los));
        float kern = exp(-dot(p*p,vec2(10.,7.)*(.76+fract(los*5.7))));
        float kerze = exp(-dot(p*p,vec2(640.,128.)));
        float x = 2.*(fract(t/(16.+19.*los))-.5)*8.-UV.x;
        float kopf = dot(vec2(x,UV.y-.13)*vec2(6.7,5.),vec2(x,UV.y-.13)*vec2(6.7,5.));
        float schatten = 1.-.73*(1.-smoothstep(.35,2.5,min(kopf,abs(x)*4.+max(0.,UV.y)*15.)));
        float saum = smoothstep(.16,.71,length(UV*vec2(1.26,.88)));
        vec3 feuer = mix(vec3(1.32,.113,.004),vec3(4.44,.68+.66*fract(los*4.4),.026),kern);
        feuer += vec3(10.,4.7,.64)*kerze;
        EMISSION = feuer*flackern*licht*(1.-.72*saum)*(.21+1.23*fract(los*3.4))*(1.-.95*blei)*schatten;
    }
}
