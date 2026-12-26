// The contact shade from fugen.rs. Small pictures inside the picture have none, and theirs is of another size.
global uniform sampler2D vorabschatten : repeat_disable, filter_nearest;
#define DABEI (ivec2(VIEWPORT_SIZE)==textureSize(vorabschatten,0))
#define FUGE (DABEI ? textureLod(vorabschatten,SCREEN_UV,0.).r : 1.)
