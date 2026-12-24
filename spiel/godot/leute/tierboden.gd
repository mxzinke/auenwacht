extends SkeletonModifier3D

# During crossfades a folded limb may swing below the ground.
const Bein = preload("res://leute/boden.gd")
var zehen: PackedInt32Array
var sohle: PackedFloat32Array

func _ready() -> void:
  var s:=get_skeleton()
  var art:=s.get_bone_name(0).get_slice("_",0)
  var namen:=["zehen_l","zehen_r"] if art in ["huhn","kraehe"] else ["hoof_l","hoof_r","toe_l","toe_r"]
  for name in namen: zehen.append(s.find_bone(art+"_"+name))
  for i in zehen: sohle.append(s.get_bone_global_rest(i).origin.y)

func _process_modification_with_delta(_delta: float) -> void:
  var s:=get_skeleton()
  for j in zehen.size():
    var i:=zehen[j]
    var hub:=sohle[j]-s.get_bone_global_pose(i).origin.y
    if hub<.0005: continue
    var knick:=i if zehen.size()==2 else i-1
    var ziel:=s.get_bone_global_pose(knick)
    ziel.origin.y+=hub
    Bein.stelle(s,knick,ziel)
