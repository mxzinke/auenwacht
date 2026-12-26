// The contact shade and the edges from fugen.rs. Small pictures inside the picture have none, and theirs is of another size.
global uniform sampler2D vorabschatten : repeat_disable, filter_linear;
// Shade, how sharp an edge stands out (above nought) or a joint goes in (below), and whether there is any.
vec3 fugenwert(vec2 uv, vec2 gross) {
	if (ivec2(gross)!=textureSize(vorabschatten,0)) return vec3(1.,0.,0.);
	// Godot takes two channels for grey and cover.
	vec2 w=textureLod(vorabschatten,uv,0.).ra;
	return w.g>0. ? vec3(w.r,(w.g*255.-128.)/127.,1.) : vec3(w.r,0.,0.);
}
#define FUGE fugenwert(SCREEN_UV,VIEWPORT_SIZE).x

// Light on the edges that stand out, shade in the joints: what a painter adds last. The sharp ones lie between two faces and are looked for
// in the picture; how far a face bends within itself it knows best. By how much the colour changes.
vec3 kantenlicht(vec3 w, vec3 norm, vec3 flach, vec3 ort, vec2 gross, mat3 zurueck, vec3 sonne, float tag, float weiss) {
	float d=-ort.z;
	float weit=max(1.,gross.y/1100.)*mix(1.5,1.,smoothstep(12.,45.,d));
	// The grain changes within a point or two: over the whole width it would count many times over.
	vec2 biegt=vec2(dFdx(flach.x)-dFdy(flach.y),dFdx(norm.x)-dFdy(norm.y));
	float eigen=clamp(biegt.x*weit*3.2,-.8,.8)+clamp((biegt.y-biegt.x)*1.3,-.5,.5);
	// What is painted round has no edges between its flat pieces: there it faces another way than the piece itself does.
	float hart=smoothstep(.955,.99,abs(dot(normalize(cross(dFdx(ort),dFdy(ort))),flach)));
	float krumm=w.y*hart+eigen*w.z*(1.-smoothstep(38.,105.,d));
	float vor=smoothstep(.06,.90,krumm), tief=smoothstep(.06,.90,-krumm);
	vec3 n=zurueck*norm;
	// Edges that look up or to the light catch most.
	float hin=.35+.40*clamp(n.y*.5+.5,0.,1.)+.45*max(dot(n,sonne),0.);
	// Under snow all edges are round and no brighter than the white beside them.
	float decke=weiss*smoothstep(.15,.55,n.y);
	vor*=1.-.92*decke;
	tief*=1.-.45*decke;
	return vec3(1.)+vor*hin*mix(vec3(1.52,1.90,2.51),vec3(1.06,1.,.88),tag)-tief*.45;
}
#define KANTEN(W,N,F) { vec3 k=kantenlicht(W,N,F,VERTEX,VIEWPORT_SIZE,mat3(INV_VIEW_MATRIX),sonnenlicht,tageslicht,schnee); ALBEDO*=k; EMISSION*=k; }
