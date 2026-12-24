extends SceneTree

# The game owns simulation, animation and scene. The recorder only moves its camera.
var aus := OS.get_environment("AUFNAHME")
var waren: Array
var spieler: Array[AnimationPlayer] = []
var spur: FileAccess
var ziel: AnimationPlayer

func _initialize() -> void:
  waren=JSON.parse_string(OS.get_environment("FOLGE"))
  spur=FileAccess.open(aus+"/bilder.tsv",FileAccess.WRITE)
  call_deferred("aufnehmen")

func name_von(sp:AnimationPlayer)->String:
  var clip:=String(sp.current_animation)
  if clip.is_empty(): return ""
  if clip.begins_with("mann_") or clip.begins_with("frau_") or clip.begins_with("kind_"): return clip
  var knoten:Node=sp.get_parent()
  for art in ["hund","katze","huhn","kraehe","ochse","reh","schaf","schwein"]:
    if knoten.has_node(art): return art+"_"+clip
  return ""

func finden(wunsch:String,zentrum:Vector2)->AnimationPlayer:
  var beste:AnimationPlayer
  var nah:=INF
  for sp in spieler:
    if not is_instance_valid(sp) or not sp.is_playing(): continue
    var gruppe:=sp.get_parent() as Node3D
    if not gruppe or not gruppe.is_visible_in_tree(): continue
    var n:=name_von(sp)
    if n.is_empty() or not n.match(wunsch): continue
    var p:=gruppe.global_position
    var d:=zentrum.distance_to(Vector2(p.x,p.z))
    if d<nah:
      nah=d
      beste=sp
  return beste

func aufnehmen()->void:
  if not current_scene: change_scene_to_file("res://spiel.tscn")
  for i in 4: await RenderingServer.frame_post_draw
  var kamera:=Camera3D.new()
  kamera.fov=32
  root.add_child(kamera)
  kamera.make_current()
  for w in waren:
    spieler.assign(root.find_children("*","AnimationPlayer",true,false))
    var zentrum:=Vector2(w[2],w[3])
    ziel=finden(w[1],zentrum)
    for versuch in 44:
      if ziel: break
      await RenderingServer.frame_post_draw
      spieler.assign(root.find_children("*","AnimationPlayer",true,false))
      ziel=finden(w[1],zentrum)
    if not ziel:
      print("Fehlt ",w[1])
      continue
    var ordner:=aus+"/"+str(w[0])
    DirAccess.make_dir_recursive_absolute(ordner)
    var dreh:float=w[4]
    var neig:float=w[5]
    var auf:=Vector3(sin(dreh)*cos(neig),sin(neig),cos(dreh)*cos(neig))
    var ort:=Vector3.ZERO
    var anfang:=true
    for i in int(w[7]):
      await process_frame
      if is_instance_valid(ziel):
        var gruppe:Node3D=ziel.get_parent()
        ort=gruppe.global_position
        var mitte:=ort+Vector3.UP*float(w[8])
        if w.size()>9: mitte+=Vector3(w[9],0,w[10])
        kamera.look_at_from_position(mitte+auf*float(w[6]),mitte)
        anfang=false
      if anfang: break
      await RenderingServer.frame_post_draw
      var bild:=root.get_texture().get_image()
      bild.save_jpg(ordner+"/%04d.jpg"%i,.96)
      var clip:=name_von(ziel) if is_instance_valid(ziel) else "fort"
      var zeit:=ziel.current_animation_position if is_instance_valid(ziel) else -1.
      spur.store_line("%s\t%d\t%s\t%.5f\t%s\t%.3f"%[w[0],i,clip,zeit,ort,w[6]])
    spur.flush()
    print("Aufnahme ",w[0])
  quit()
