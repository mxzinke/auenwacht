@tool
extends EditorScenePostImport

# Godot adds tracks for all skeletons while normalizing clip sets.
func _post_import(szene: Node) -> Object:
  for spieler in szene.find_children("*", "AnimationPlayer", true, false):
    for name in spieler.get_animation_list():
      if name == "RESET":
        continue
      var art := String(name).get_slice("_", 0)
      var clip: Animation = spieler.get_animation(name)
      for i in range(clip.get_track_count() - 1, -1, -1):
        if clip.track_get_path(i).get_name(0) != art:
          clip.remove_track(i)
  for s in szene.find_children("*","Skeleton3D",true,false):
    if s.get_bone_name(0).get_slice("_",0) in ["mann","frau","kind"]:
      var fuss = preload("res://leute/boden.gd").new()
      fuss.name = "Standbein"
      s.add_child(fuss)
      fuss.owner = szene
    else:
      var pfote = preload("res://leute/tierboden.gd").new()
      pfote.name="Pfote"
      s.add_child(pfote)
      pfote.owner=szene
  return szene
