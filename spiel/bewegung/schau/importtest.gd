extends SceneTree

const PFAD := "res://leute/"

func _initialize() -> void:
  var anzahl := 0
  var geraete: Node = load(PFAD+"geraete.glb").instantiate()
  var waren: Node = load(PFAD+"waren.glb").instantiate()
  assert(waren.get_child_count()==15)
  for ware in waren.get_children():
    assert(ware.mesh.get_faces().size()<=3000)
    var box: AABB = ware.mesh.get_aabb()
    assert(absf(box.position.y)<.001 and Vector2(box.get_center().x,box.get_center().z).length()<.001)
  for datei in ["leute","tiere"]:
    var quelle := "clips" if datei=="leute" else "tiere"
    var daten: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(PFAD+quelle+".json")).clips
    var szene: Node = load(PFAD+datei+".glb").instantiate()
    var spieler: AnimationPlayer = szene.find_children("*","AnimationPlayer",true,false)[0]
    var netze := szene.find_children("*","MeshInstance3D",true,false)
    assert(netze.size()==(432 if datei=="leute" else 24))
    for name in daten:
      assert(spieler.has_animation(name),name)
      var clip := spieler.get_animation(name)
      var art := str(name).get_slice("_",0)
      assert(clip.get_track_count()>0 and absf(clip.length-daten[name].dauer)<.001,name)
      for i in clip.get_track_count():
        assert(clip.track_get_path(i).get_name(0)==art,name)
      for g in [daten[name],daten[name].get("zusatz"),daten[name].get("dritter")]:
        if not g or not g.geraet: continue
        assert(geraete.find_child(g.geraet,true,false)!=null,g.geraet)
        var skelett: Skeleton3D = szene.get_node(art).find_children("*","Skeleton3D",true,false)[0]
        assert(skelett.find_bone(g.knochen)>=0,g.knochen)
      anzahl+=1
    szene.free()
  waren.free()
  geraete.free()
  print("Godot-Import bestanden, ",anzahl," Clips, Gestelle, Anbaupunkte und 15 Waren.")
  quit()
