extends SceneTree

var pfad := ProjectSettings.globalize_path("res://ausgabe/daten/")
var aus := ProjectSettings.globalize_path("res://ausgabe/")
var kamera := Camera3D.new()
var leute: Node
var werkzeug: Node
var daten: Dictionary

func einlesen(datei: String) -> Node:
  var doc := GLTFDocument.new()
  var state := GLTFState.new()
  var fehler := doc.append_from_file(pfad + datei + ".glb", state)
  if fehler != OK:
    push_error("Kann " + datei + " nicht öffnen")
    quit(1)
    return null
  return doc.generate_scene(state, 60, false, false)

func licht(ort: Vector3, staerke: float, farbe: Color, schatten: bool) -> void:
  var sonne := DirectionalLight3D.new()
  root.add_child(sonne)
  sonne.position = ort
  sonne.look_at_from_position(ort,Vector3.ZERO)
  sonne.light_color = farbe
  sonne.light_energy = staerke
  sonne.shadow_enabled = schatten
  sonne.directional_shadow_max_distance = 15
  sonne.shadow_bias = .04

func _initialize() -> void:
  if not OS.get_environment("FIGUR").is_empty(): aus += OS.get_environment("FIGUR")+"/"
  daten = JSON.parse_string(FileAccess.get_file_as_string(pfad+"clips.json")).clips
  leute = einlesen("leute")
  werkzeug = einlesen("geraete")
  kamera.projection = Camera3D.PROJECTION_ORTHOGONAL
  root.add_child(kamera)
  kamera.position = Vector3(0,1.27,5)
  kamera.look_at_from_position(kamera.position,Vector3(0,.92,0))
  var welt := Environment.new()
  welt.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
  welt.ambient_light_color = Color(.91,.94,1)
  welt.ambient_light_energy = .66
  kamera.environment = welt
  licht(Vector3(3,5,4),1.95,Color(1,.87,.7),true)
  licht(Vector3(-2,3,-3),1.55,Color(1,.91,.7),false)
  var boden := MeshInstance3D.new()
  boden.mesh = PlaneMesh.new()
  boden.mesh.size = Vector2(140,140)
  boden.material_override = StandardMaterial3D.new()
  boden.material_override.albedo_color = Color(.285,.305,.278)
  root.add_child(boden)
  call_deferred("reihe")

func reihe() -> void:
  for name in OS.get_cmdline_user_args():
    if not name in daten:
      push_error("Unbekannter Clip "+name)
      quit(1)
      return
    await zeigen(name)
  leute.free()
  werkzeug.free()
  quit()

func zeigen(name: String) -> void:
  var clip: Dictionary = daten[name]
  var art := name.get_slice("_",0)
  var typ := OS.get_environment("FIGUR")
  if typ.is_empty(): typ = "0_0"
  var ziel := art + typ
  var groesse := 2.04
  if art=="kind": groesse = 1.53
  if "hacken" in name: groesse=2.91
  if "schulter" in name: groesse=2.91
  if "faellen" in name: groesse=2.54
  if "angeln" in name: groesse=3.75
  if "liegen" in name: groesse=2.33
  if "saegen" in name: groesse=2.23
  if "sturz" in name: groesse=2.53
  if clip.geraet=="schwert": groesse=2.92
  if "schmieden" in name: groesse=2.58
  if "winken" in name or "tanzen" in name: groesse*=1.08
  kamera.size = groesse
  kamera.position.y = (.73 if "liegen" in name else groesse*.47+.35)
  var varianten: Array = []
  var aufnahme := Node3D.new()
  root.add_child(aufnahme)
  for seite in [false,true]:
    var achse := Node3D.new()
    aufnahme.add_child(achse)
    achse.position.x = (.44 if seite else -.44)*groesse
    if seite:
      achse.rotation.y=PI/2
      if "angeln" in name: achse.position.x -= .98
      elif "sturz" in name: achse.position.x += .64 if name.ends_with("_2") else -.64
      elif clip.geraet=="schwert" or "schmieden" in name: achse.position.x -= .49
      elif "saegen" in name: achse.position.x -= .46
      elif "schulter" in name: achse.position.x += .025
      elif "liegen" not in name and "schulter" not in name: achse.position.x -= .215
    platz(achse,name,seite,{"mann":1.0,"frau":.89,"kind":.665}[art])
    var szene := leute.duplicate()
    achse.add_child(szene)
    var skelett: Skeleton3D
    for figur in szene.find_children("*","MeshInstance3D",true,false):
      figur.visible = figur.name==ziel
      if figur.visible: skelett = figur.get_node(figur.skeleton)
    if not skelett:
      szene.print_tree_pretty()
      push_error("Figur fehlt "+ziel)
      quit(1)
      return
    var spieler: AnimationPlayer = szene.find_children("*","AnimationPlayer",true,false)[0]
    spieler.callback_mode_process = AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL
    spieler.play(name)
    var geraete := []
    for teil in [clip,clip.get("zusatz")]:
      if not teil or not teil.geraet: continue
      var geraet: Node3D = werkzeug.find_child(teil.geraet,true,false).duplicate()
      achse.add_child(geraet)
      var index := skelett.find_bone(teil.knochen)
      var ort: Array = teil.ort
      var q: Array = teil.drehung
      var lage := Transform3D(Basis(Quaternion(q[0],q[1],q[2],q[3])),Vector3(ort[0],ort[1],ort[2]))
      geraete.append([geraet,index,lage])
    varianten.append([spieler,skelett,geraete])
  var bilder := 10 if OS.get_environment("BOGEN")=="1" else roundi(clip.dauer*30)
  DirAccess.make_dir_recursive_absolute(aus + name)
  for i in bilder:
    var zeit: float = clip.dauer*i/(bilder if clip.schleife else bilder-1)
    for treffer in clip.treffer:
      if roundi(treffer/clip.dauer*bilder)==i: zeit=treffer
    for v in varianten:
      v[0].seek(zeit,true)
      for g in v[2]:
        g[0].transform = v[1].get_bone_global_pose(g[1])*g[2]
    await RenderingServer.frame_post_draw
    root.get_texture().get_image().save_jpg(aus+name+"/%04d.jpg"%i,.96)
  aufnahme.free()
  print(name," ",bilder," Bilder")

func holz(achse: Node3D, ort: Vector3, mass: Vector3, rund=false) -> MeshInstance3D:
  var teil := MeshInstance3D.new()
  if rund:
    teil.mesh = CylinderMesh.new()
    teil.mesh.top_radius = mass.x
    teil.mesh.bottom_radius = mass.x*1.04
    teil.mesh.height = mass.y
  else:
    teil.mesh = BoxMesh.new()
    teil.mesh.size = mass
  teil.material_override = StandardMaterial3D.new()
  teil.material_override.albedo_color = Color(.39,.245,.14) if rund else Color(.53,.36,.19)
  teil.position = ort
  achse.add_child(teil)
  return teil

func platz(achse: Node3D, name: String, seite: bool, m: float) -> void:
  if "sitzen" in name or "essen" in name:
    holz(achse, Vector3(0,.416,-.086)*m,Vector3(.68,.084,.35)*m)
    for x in [-.24,.24]:
      holz(achse,Vector3(x,.19,-.086)*m,Vector3(.08,.38,.28)*m)
  if "saegen" in name:
    holz(achse,Vector3(.12,.83,.69)*m,Vector3(.125,1.08,0)*m,true).rotation.z=PI/2
    for x in [.005,.44]:
      for s in [-1,1]:
        holz(achse,Vector3(x,.411,.69+.094*s)*m,Vector3(.071,.91,.071)*m).rotation.x=-s*.39
  if "hacken" in name:
    var h := .882*m-.224
    var z := .433*m+.66
    holz(achse,Vector3(0,h*.32,z),Vector3(.235,h*.64,0),true)
    holz(achse,Vector3(0,h*.82,z),Vector3(.103,h*.36,0),true)
  if "faellen" in name:
    if not seite: achse.rotation.y=.39
    holz(achse,Vector3(.345,1.2,.395*m+.665),Vector3(.174,2.4,0),true)
  if "haemmern" in name and seite:
    holz(achse,Vector3(-.19*m,.91,.663*m+.18),Vector3(.24,1.82,.082))
  if "liegen" in name:
    holz(achse,Vector3(0,.018,0)*m,Vector3(.78,.036,1.93)*m)
    holz(achse,Vector3(0,.057,-.666)*m,Vector3(.44,.082,.347)*m)
  if "schieben" in name:
    for s in [-1,1]:
      holz(achse,Vector3(s*.245,.9,.418*m+.23),Vector3(.04,.04,.68))
  if "kneten" in name:
    holz(achse,Vector3(0,.82,.5*m),Vector3(.84,.06,.58))
    holz(achse,Vector3(0,.868,.47*m),Vector3(.135,.032,0),true).scale.z=1.33
  if "schmieden" in name:
    holz(achse,Vector3(0,.318,1),Vector3(.215,.636,0),true)
    holz(achse,Vector3(0,.693,1),Vector3(.47,.114,.217)).material_override.albedo_color=Color(.28,.29,.29)
