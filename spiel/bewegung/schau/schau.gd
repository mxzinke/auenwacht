extends SceneTree

var pfad := ProjectSettings.globalize_path("res://ausgabe/daten/")
var aus := ProjectSettings.globalize_path("res://ausgabe/")
var boden := MeshInstance3D.new()
var leitern: Array[Node3D] = []
var kamera := Camera3D.new()
var leute: Node
var tiere: Node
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
  daten.merge(JSON.parse_string(FileAccess.get_file_as_string(pfad+"tiere.json")).clips)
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
  boden.mesh = PlaneMesh.new()
  boden.mesh.size = Vector2(200,200)
  boden.material_override = StandardMaterial3D.new()
  boden.material_override.albedo_color = Color(.285,.305,.278)
  root.add_child(boden)
  call_deferred("reihe")

func reihe() -> void:
  for name in OS.get_cmdline_user_args():
    if not name.get_slice("_mit_",0) in daten:
      push_error("Unbekannter Clip "+name)
      quit(1)
      return
    await zeigen(name)
  if tiere: tiere.free()
  leute.free()
  werkzeug.free()
  quit()

func zeigen(titel: String) -> void:
  var name := titel.get_slice("_mit_",0)
  var gegner := titel.get_slice("_mit_",1) if "_mit_" in titel else ""
  var clip: Dictionary = daten[name]
  var art := name.get_slice("_",0)
  var typ := OS.get_environment("FIGUR")
  var tier := art not in ["mann","frau","kind"]
  if (tier or "scheren" in name) and not tiere: tiere=einlesen("tiere")
  if typ.is_empty(): typ = "_0" if tier else "0_0"
  var ziel := art + typ
  var groesse := 2.04
  if art=="kind": groesse = 1.53
  if "erwischt" in name: groesse=2.53
  if "hacken" in name: groesse=2.91
  if "schulter" in name: groesse=2.91
  if "faellen" in name: groesse=2.54
  if clip.geraet=="angel": groesse=3.75
  if "schoepfen" in name: groesse=2.62
  if "scheren" in name: groesse=2.12
  if "liegen" in name and "bahre" not in name: groesse=2.33
  if "bahre" in name: groesse=3.89
  if "aufrappeln" in name: groesse=2.86
  if "saegen" in name: groesse=2.23
  if "sturz" in name: groesse=2.53
  if clip.geraet=="schwert": groesse=2.92
  if "schmieden" in name: groesse=2.58
  if "schuss" in name: groesse=2.54
  if "stoss" in name: groesse=3.21
  if "wachgang" in name or "wache_stehen" in name: groesse=2.78
  if "tragen_eimer" in name: groesse=2.24
  if "anstossen" in name and gegner: groesse=2.41
  if "strecken" in name: groesse*=1.17
  if "umarmen" in name and gegner: groesse=2.49
  if "kind_an_hand" in name and gegner: groesse=2.42
  if "jubeln" in name: groesse*=1.13
  if "winken" in name or "tanzen" in name: groesse*=1.08
  if tier:
    groesse = {"hund":1.55,"katze":1.08,"schaf":1.90,"schwein":1.84,"ochse":3.64,"reh":2.36,"huhn":.82,"kraehe":1.27}[art]
    if "auffliegen" in name: groesse=1.48
  leitern.clear()
  boden.visible = "steigen" not in name and "decken" not in name
  if "steigen" in name: groesse=2.39
  if "decken" in name: groesse=1.99
  kamera.size = groesse
  kamera.position.y = (.73 if "liegen" in name else groesse*.47+.35)
  kamera.position.z=5.
  if "bahre" in name or "aufrappeln" in name or "sturz" in name:
    kamera.position.z=21.
    kamera.position.y=2.40 if "bahre" in name else 2.28
  if "steigen" in name: kamera.position.y=.99
  if "decken" in name: kamera.position.y=.794
  if tier:
    kamera.position.y = groesse*(.45 if "flieg" in name else .30)+.35
    if name=="kraehe_fliegen": kamera.position.y = 1.31
  if OS.get_environment("DREI")=="1":
    kamera.projection=Camera3D.PROJECTION_PERSPECTIVE
    kamera.fov=rad_to_deg(2*atan(groesse/6.))
    kamera.position.z=3.
    kamera.position.y-=.14
  var varianten: Array = []
  var aufnahme := Node3D.new()
  root.add_child(aufnahme)
  for seite in [false,true]:
    var achse := Node3D.new()
    aufnahme.add_child(achse)
    achse.position.x = (.44 if seite else -.44)*groesse
    if seite:
      achse.rotation.y=PI/2
      if clip.geraet=="angel": achse.position.x -= .98
      elif "schoepfen" in name: achse.position.x -= .67
      elif "erwischt" in name: achse.position.x+=.174
      elif "aufrappeln" in name: achse.position.x+=.54
      elif "sturz" in name: achse.position.x += .64 if name.ends_with("_2") else -.64
      elif clip.geraet=="schwert" or "schmieden" in name: achse.position.x -= .49
      elif "stoss" in name: achse.position.x-=.55
      elif "steigen" in name or "decken" in name: achse.position.x-=.03
      elif "saegen" in name: achse.position.x -= .46
      elif "schulter" in name: achse.position.x += .025
      elif "liegen" not in name and "schulter" not in name: achse.position.x -= .215
    if tier:
      achse.position.x = (.44 if seite else -.44)*groesse
      if seite: achse.position.x -= {"katze":-.075,"ochse":.316,"schwein":.112,"schaf":.11,"reh":.181}.get(art,0.)
    else: platz(achse,name,seite,{"mann":1.0,"frau":.89,"kind":.665}[art])
    if "bahre" in name:
      achse.rotation.y=PI/2 if seite else -.64
      achse.position.x=(.44 if seite else -.44)*groesse
      if name.ends_with("_bahre"):
        for q in [1,-1]:
          var ort:=Node3D.new()
          achse.add_child(ort)
          ort.position.z=q*1.15
          varianten.append(figur(ort,ziel,name,false))
      var liege:=Node3D.new()
      achse.add_child(liege)
      liege.position.y=.80
      liege.add_child(werkzeug.find_child("bahre",true,false).duplicate())
      varianten.append(figur(liege,art+"0_0",art+"_bahre_liegen",false))
    elif gegner=="kind" and "umarmen" in name:
      achse.rotation.y=PI/2 if seite else -.37
      achse.position.x=(.44 if seite else -.44)*groesse
      for q in [1,-1]:
        var ort:=Node3D.new()
        achse.add_child(ort)
        ort.position.z=-q*.265
        ort.rotation.y=PI if q<0 else 0
        varianten.append(figur(ort,ziel if q>0 else "kind0_0",name if q>0 else "kind_umarmen",false))
    elif gegner=="kind":
      if seite: achse.rotation.y=1.09
      for q in [1,-1]:
        var ort:=Node3D.new()
        achse.add_child(ort)
        ort.position.x=-q*.2925
        varianten.append(figur(ort,ziel if q>0 else "kind0_0",name if q>0 else "kind_kind_an_hand",false))
    elif gegner:
      achse.rotation.y=PI/2 if seite else -1.02
      achse.position.x=(.44 if seite else -.44)*groesse
      for q in [1,-1]:
        var ort := Node3D.new()
        achse.add_child(ort)
        ort.position.z=-q*(.55 if gegner=="anstossen" else .675)
        ort.rotation.y=PI if q<0 else 0
        var typname := art+("_wache_0" if q==1 else "_raeuber_0") if art=="mann" else art+"0_0"
        if gegner=="anstossen":
          var gast:=art if q>0 else ("frau" if art=="mann" else "mann")
          varianten.append(figur(ort,gast+"0_0",gast+"_anstossen",false))
        else:
          varianten.append(figur(ort,typname,name if q==1 else art+"_"+gegner,false))
    else:
      varianten.append(figur(achse,ziel,name,tier))
      if "scheren" in name:
        var weide:=Node3D.new()
        achse.add_child(weide)
        weide.position.z=.68
        weide.rotation.y=PI/2
        varianten.append(figur(weide,"schaf_0","schaf_geschoren_werden",true))
      if "schoepfen" in name:
        holz(achse,Vector3(0,.499,.322),Vector3(1.34,.998,.34))
        holz(achse,Vector3(0,1.942,1.53),Vector3(1.46,.126,.126))
  var bilder := 10 if OS.get_environment("BOGEN")=="1" else roundi(clip.dauer*30)
  DirAccess.make_dir_recursive_absolute(aus + titel)
  for i in bilder:
    var zeit: float = clip.dauer*i/(bilder if clip.schleife else bilder-1)
    for treffer in clip.treffer:
      if roundi(treffer/clip.dauer*bilder)==i: zeit=treffer
    for leiter in leitern:
      leiter.position = leiter.basis.y*zeit*clip.tempo*(1 if "absteigen" in name else -1)
    for v in varianten:
      v[0].seek(minf(zeit,v[0].current_animation_length),true)
      for g in v[2]:
        g[0].transform = v[1].get_bone_global_pose(g[1])*g[2]
      if clip.geraet=="pfeil":
        var pfeil: Node3D=v[2][0][0]
        var bogen: Node3D=v[2][1][0]
        var ende:=bogen.position+Vector3(0,.05,-.193)
        var los:=smoothstep(1.51,1.569,zeit) if "schuss" in name else 0.
        var nocke:=pfeil.position.lerp(ende,los)
        pfeil.position=nocke+Vector3.BACK*maxf(0,zeit-1.569)*15.*los
        pfeil.visible=zeit<1.639 or "bogen_stehen" in name
        for j in 2:
          var sehne: MeshInstance3D=v[3][j]
          var punkt:=bogen.position+Vector3(0,.67*(2*j-1),-.193)
          sehne.position=(punkt+nocke)*.5
          sehne.quaternion=Quaternion(Vector3.UP,(punkt-nocke).normalized())
          sehne.scale.y=punkt.distance_to(nocke)
    var bild: Image
    if OS.get_environment("DREI")=="1":
      for j in 2:
        kamera.position.x=(.44 if j else -.44)*groesse
        await RenderingServer.frame_post_draw
        var sicht:=root.get_texture().get_image()
        var breite:=sicht.get_width()>>1
        if not bild: bild=Image.create_empty(breite*2,sicht.get_height(),false,sicht.get_format())
        bild.blit_rect(sicht,Rect2(breite>>1,0,breite,sicht.get_height()),Vector2i(breite*j,0))
    else:
      await RenderingServer.frame_post_draw
      bild=root.get_texture().get_image()
    bild.save_jpg(aus+titel+"/%04d.jpg"%i,.96)
  aufnahme.free()
  print(titel," ",bilder," Bilder")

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
  if "verkaufen" in name and seite:
    holz(achse,Vector3(0,.816,.553)*m,Vector3(.92,.065,.515)*m)
    for x in [-.29,.29]:
      holz(achse,Vector3(x,.41,.553)*m,Vector3(.066,.81,.113)*m)
  if "decken" in name:
    var dach:=Node3D.new()
    achse.add_child(dach)
    dach.rotation.x=-PI/4
    for i in 5: holz(dach,Vector3(-.42+.21*i,-.023,0),Vector3(.205,.046,2.4))
    if not name.ends_with("_2"): holz(dach,Vector3(0,.0095,.725*m),Vector3(.196,.019,.286))
    if not seite: achse.rotation.y=2.62
  if "steigen" in name:
    var leiter:=Node3D.new()
    achse.add_child(leiter)
    leitern.append(leiter)
    leiter.rotation.x=PI/10
    for x in [-.282,.282]: holz(leiter,Vector3(x,.3,0),Vector3(.046,5.6,.062))
    for i in range(-8,11): holz(leiter,Vector3(0,.30*i,0),Vector3(.018,.58,0),true).rotation.z=PI/2
    if not seite: achse.rotation.y=2.77
  if "sitzen" in name or "essen" in name or "hinsetzen" in name or "aufstehen" in name:
    holz(achse, Vector3(0,.416,-.086)*m,Vector3(.68,.084,.35)*m)
    for x in [-.24,.24]:
      holz(achse,Vector3(x,.19,-.086)*m,Vector3(.08,.38,.28)*m)
  if "saegen" in name:
    for x in [-.93,.93]:
      for se in [-1,1]:
        holz(achse,Vector3(x,.49,.68+.094*se),Vector3(.071,1.14,.071)).rotation.x=-se*.58
  if "hacken" in name:
    holz(achse,Vector3(0,.3005,1.055),Vector3(.39,.601,0),true)
  if "faellen" in name:
    if not seite: achse.rotation.y=.39
    holz(achse,Vector3(0,1.2,.95),Vector3(.174,2.4,0),true)
  if "haemmern" in name:
    holz(achse,Vector3(0,.695,.62),Vector3(1.56,.17,.165))
  if "liegen" in name and "bahre" not in name:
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

  if "klopfen" in name and seite:
    holz(achse,Vector3(-.165,.91,.647)*m,Vector3(.302,1.82,.044)*m)

# Body and head lie apart: mann1_0 wears mann_k1_0.
func teile(ziel: String) -> Array:
  var r := [ziel]
  var x := RegEx.create_from_string("^([a-z]+?)(\\d+|_[a-z]+)_(\\d)$").search(ziel)
  if x:
    r.append("%s_k%s_%d" % [x.get_string(1),x.get_string(2),mini(int(x.get_string(3)),1)])
  return r

func figur(achse: Node3D,ziel: String,name: String,tier: bool) -> Array:
    var clip: Dictionary=daten[name]
    var szene := tiere.duplicate() if tier else leute.duplicate()
    achse.add_child(szene)
    var skelett: Skeleton3D
    for figur in szene.find_children("*","MeshInstance3D",true,false):
      figur.visible = String(figur.name) in teile(ziel)
      if figur.name==ziel: skelett = figur.get_node(figur.skeleton)
    if not skelett:
      szene.print_tree_pretty()
      push_error("Figur fehlt "+ziel)
      quit(1)
      return []
    var spieler: AnimationPlayer = szene.find_children("*","AnimationPlayer",true,false)[0]
    spieler.callback_mode_process = AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL
    spieler.play(name)
    var geraete := []
    for teil in [clip,clip.get("zusatz"),clip.get("dritter")]:
      if not teil or not teil.geraet: continue
      var geraetname: String=teil.geraet
      if geraetname=="schild" and "raeuber" in ziel: geraetname="schild_alt"
      var geraet: Node3D = werkzeug.find_child(geraetname,true,false).duplicate()
      achse.add_child(geraet)
      var index := skelett.find_bone(teil.knochen)
      var ort: Array = teil.ort
      var q: Array = teil.drehung
      var lage := Transform3D(Basis(Quaternion(q[0],q[1],q[2],q[3])),Vector3(ort[0],ort[1],ort[2]))
      geraete.append([geraet,index,lage])
      if geraetname=="angel" or geraetname=="eimer" and "schoepfen" in name:
        var seil:=MeshInstance3D.new()
        seil.mesh=werkzeug.find_child("strick",true,false).mesh
        seil.set_script(load(pfad+"seil.gd"))
        seil.set("skelett",skelett)
        seil.set("gruppe",&"brunnen" if geraetname=="eimer" else &"fang" if name.ends_with("_fang") else &"angel")
        geraet.add_child(seil)
    var sehne: Array=[]
    if clip.geraet=="pfeil":
      for j in 2:
        sehne.append(holz(achse,Vector3.ZERO,Vector3(.004,1.,.004)))
    return [spieler,skelett,geraete,sehne]
