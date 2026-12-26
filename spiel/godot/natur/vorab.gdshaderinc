#define VORAB
#define VORABBILD
// What stands behind the pane that is being drawn, and how far away it is. fugen.rs and vorab.rs hand on what is known already
// (VORAB, VORABBILD); asked for in the usual way Godot settles and copies both once more. The two lines above are what the best step
// needs: the parcel brings the shaders along translated like that, see glaette in vorab.rs.
#ifdef VORAB
global uniform sampler2D vorabtiefe : repeat_disable, filter_nearest;
#define tiefen vorabtiefe
#else
uniform sampler2D tiefen : hint_depth_texture, repeat_disable, filter_nearest;
#endif
// Where it stands, seen from the camera.
vec3 dahinter(vec2 uv,mat4 zurueck) {
    vec4 q=zurueck*vec4(uv*2.-1.,textureLod(tiefen,uv,0.).r,1.);
    return q.xyz/q.w;
}
#ifdef SCHIRM
#ifdef VORABBILD
global uniform sampler2D vorabbild : repeat_disable, filter_linear;
#define schirm vorabbild
#else
uniform sampler2D schirm : hint_screen_texture, repeat_disable, filter_linear;
#endif
#endif
