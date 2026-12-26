// The contact shade from fugen.rs, as Godot mixes in its own. Small pictures inside the picture have none, and theirs is of another size.
global uniform sampler2D vorabschatten : repeat_disable, filter_linear;
#define FUGE (ivec2(VIEWPORT_SIZE)==textureSize(vorabschatten,0) ? textureLod(vorabschatten,SCREEN_UV,0.).r : 1.)
