#define VORAB
#define NORMALEN
// What stands behind the pane that is being drawn, and how far away it is. With smoothed edges vorab.rs hands on what
// the chip has settled already (VORAB); asked for in the usual way Godot settles and copies both once more.
#ifdef VORAB
global uniform sampler2D vorabtiefe : repeat_disable, filter_nearest;
#define tiefen vorabtiefe
#ifdef SCHIRM
global uniform sampler2D vorabbild : repeat_disable, filter_linear;
#define schirm vorabbild
#endif
#else
uniform sampler2D tiefen : hint_depth_texture, repeat_disable, filter_nearest;
#ifdef SCHIRM
uniform sampler2D schirm : hint_screen_texture, repeat_disable, filter_linear;
#endif
#endif
