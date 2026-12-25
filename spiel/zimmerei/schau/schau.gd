extends Node3D
var kamera := Camera3D.new()
var sonne := DirectionalLight3D.new()
var umgebung := Environment.new()
var stoffe := {}
var texturen := {}
var ausstattung:Node3D
var grund := MeshInstance3D.new()
var modell: Node3D
var ort := Vector3.ZERO
var abstand := 15.0

func textur(name:String):
  if not name in texturen:
    var bild := Image.load_from_file(ProjectSettings.globalize_path("res://../../godot/stoffe/"+name+".png"))
    bild.generate_mipmaps()
    texturen[name] = ImageTexture.create_from_image(bild)
  return texturen[name]

func stoff(name:String):
  if not name in stoffe:
    var m := ShaderMaterial.new()
    if name=="glas":
      m.shader = Shader.new()
      var quelle=FileAccess.get_file_as_string("res://../../godot/shader/glas.gdshader")
      m.shader.code=quelle.replace("instance uniform","uniform").replace(" : instance_index(2)","").replace("fortschritt","stand")
      stoffe[name]=m
      return m
    m.shader = preload("res://stoff.gdshader")
    var schluessel=name
    if name=="eisen": name="erde"
    if name=="pflanze": name="tuch"
    var muster := true
    m.set_shader_parameter("muster",muster)
    if muster:
      m.set_shader_parameter("farbe",textur(name))
      m.set_shader_parameter("relief",textur(name+"_n"))
      m.set_shader_parameter("rau",textur(name+"_r"))
      if name in ["ziegel","schindel"]: m.set_shader_parameter("kachel",1.0)
    stoffe[schluessel]=m
    return m
  return stoffe[name]

func laden(art:String):
  var glb := GLTFDocument.new()
  var daten := GLTFState.new()
  var fehler := glb.append_from_file("res://aus/"+art+".glb",daten)
  if fehler: return null
  var wurzel := glb.generate_scene(daten)
  add_child(wurzel)
  ausstattung=preload("res://ausstattung.gd").new()
  wurzel.add_child(ausstattung)
  var teile := wurzel.find_children("*","MeshInstance3D",true,false)
  if wurzel is MeshInstance3D: teile.append(wurzel)
  for teil in teile:
    for i in teil.mesh.get_surface_count():
      var name_stoff = teil.mesh.surface_get_material(i).resource_name.to_lower()
      teil.set_surface_override_material(i,stoff(name_stoff.rstrip("0123456789")))
  if not art.ends_with("-leiter"): ausstattung.beladen(art)
  return wurzel

func bild(name:String, richtung:Vector3, stand:=1.0, abend:=false):
  ausstattung.visible=stand==1.0
  for lampe in find_children("*","OmniLight3D",true,false): lampe.visible=abend
  for s in stoffe.values(): s.set_shader_parameter("stand",stand)
  if "glas" in stoffe: stoffe.glas.set_shader_parameter("licht",1.35 if abend else 0.0)
  umgebung.background_color=Color("2b3c58") if abend else Color("accbdc")
  sonne.light_color = Color("99ccff") if abend else Color("fff0d6")
  sonne.light_energy = 0.39 if abend else 1.49
  umgebung.ambient_light_energy = 0.23 if abend else 0.79
  umgebung.ambient_light_color = Color("6c91c5") if abend else Color("d2dff4")
  kamera.position = ort+richtung.normalized()*abstand
  kamera.look_at(ort)
  await get_tree().process_frame
  await RenderingServer.frame_post_draw
  get_viewport().get_texture().get_image().save_png("res://aus/"+name+".png")

func setze(art:String, p:Vector3, winkel:=0.):
  var ding=laden(art)
  ding.position=p
  ding.rotation.y=winkel
  return ding

func fest():
  laden("Marktplatz")
  var platz=JSON.parse_string(FileAccess.get_file_as_string("res://aus/Marktplatz.json"))
  var sorte=0
  for stelle in platz.plaetze:
    if stelle[0]=="stand":
      var p=stelle[1]
      if sorte!=3: setze("Stand"+str(sorte),Vector3(p[0],p[1],p[2]),stelle[2])
      sorte+=1
  var winkel=3.*1.047+0.6
  for ding in [["Buehne",0.,6.8,winkel+PI],["Maibaum",0.56,7.2,2.7],["Fasstisch",-0.56,7.4,3.],["Fasstisch",2.6,7.2,3.3]]:
    var p=Vector3(0.,0.044,ding[2]).rotated(Vector3.UP,winkel+ding[1])
    setze(ding[0],p,ding[3])
  setze("Marktglocke",Vector3(7.8,0.044,-7.6),-0.6)
  for p in [Vector3(-8.,0.044,8.),Vector3(8.,0.044,8.),Vector3(-8.,0.044,-8.)]:
    setze("Marktfaehnchen",p)
  setze("Lichterkette",Vector3(0.,0.044,8.4))
  for x in [-8.4,8.4]: setze("Lichterkette",Vector3(x,0.044,0.),PI/2.)
  ort=Vector3(0.,1.35,0.)
  abstand=24.
  await bild("Festtag",Vector3(0.39,0.76,1.))
  await bild("Festnacht",Vector3(0.39,0.76,1.),1.,true)

func bauschritt(haus:Node3D,stand:float):
  ausstattung.visible=false
  for teil in [haus]+haus.find_children("*","MeshInstance3D",true,false):
    if teil is MeshInstance3D and not ausstattung.is_ancestor_of(teil):
      for i in teil.mesh.get_surface_count():
        var kopie=teil.get_surface_override_material(i).duplicate()
        kopie.set_shader_parameter("stand",stand)
        teil.set_surface_override_material(i,kopie)

func bauplatz():
  bauschritt(laden("Saat0"),0.518)
  setze("Geruest",Vector3(0.,0.,5.18))
  setze("Kran",Vector3(5.24,0.,0.),PI/2.)
  setze("Kalkgrube",Vector3(-4.2,0.,5.41))
  setze("Bretterstapel",Vector3(4.5,0.,5.75))
  ort=Vector3(0.,2.6,1.7)
  abstand=21.4
  await bild("Bauplatz",Vector3(0.63,0.54,1.))

func lager():
  setze("Zelt0",Vector3(-1.24,0.,-2.94),0.18)
  setze("Zelt1",Vector3(-3.62,0.,0.39),1.41)
  setze("Zelt2",Vector3(2.31,0.,-2.25),-0.887)
  setze("Sitzstamm",Vector3(-1.17,0.,0.61),1.43)
  setze("Sitzstamm",Vector3(0.083,0.,1.89),0.14)
  setze("Sitzstamm",Vector3(1.48,0.,0.478),-1.11)
  setze("Beutehaufen",Vector3(3.21,0.,1.29),-0.79)
  setze("Lagerfeuer",Vector3(0.19,0.,0.434))
  ort=Vector3(0.,0.92,-0.507)
  abstand=11.42
  await bild("Lagerplatz",Vector3(0.43,0.44,1.))
  await bild("Raeubernacht",Vector3(0.43,0.44,1.),1.,true)

func punkt(p:Array):
  return Vector3(p[0],p[1],p[2])

func dachprobe():
  for art in ["Saat3","Saat4","Handwerkerhaus","Bauernhof","Taverne","Gaestekammer"]:
    var daten=JSON.parse_string(FileAccess.get_file_as_string("res://aus/"+art+".json"))
    var d=daten.dachdecker
    var fuss=punkt(d.fuss)
    var hoch=(punkt(d.kopf)-fuss).normalized()
    var quer=Vector3.UP.cross(hoch).normalized()
    var aussen=quer.cross(Vector3.UP).normalized()*-1.
    var richtung=aussen+quer*0.52+Vector3.UP*0.65
    ort=Vector3.UP*(punkt(d.kopf).y*0.52+1.14)+aussen*0.95
    abstand=max(daten.mass[0],daten.mass[1])*1.72+3.1
    if art=="Saat4": abstand+=2.35
    var haus=laden(art)
    if art=="Saat3":
      for schritt in [71,76,81,86,91]:
        await bild("Reihe"+str(schritt),richtung,schritt/100.)
    bauschritt(haus,0.895)
    var teile=[haus]
    var leiter=setze(art+"-leiter",fuss)
    leiter.basis=Basis(quer,hoch,quer.cross(hoch))
    teile.append(leiter)
    for platz in d.plaetze:
      var kiste=setze("Kiste",punkt(platz[0]),platz[1])
      kiste.rotate_object_local(Vector3.RIGHT,-platz[2])
      kiste.scale=Vector3.ONE*0.49
      teile.append(kiste)
    await bild(art+"-decker",richtung)
    ort=punkt(d.kopf)-aussen*0.448
    abstand=3.63
    await bild(art+"-knie",aussen*0.34+Vector3.UP*0.42+quer)
    for teil in teile: teil.queue_free()
    await get_tree().process_frame
  for art in ["Saat3Alt","Saat3","Saat4","Bauernhof"]:
    if not FileAccess.file_exists("res://aus/"+art+".glb"): continue
    var haus=laden(art)
    ort=Vector3.UP*4.85
    abstand=18. if art=="Bauernhof" else 14.5
    await bild(art+"-sonne",Vector3(-1.,0.74,0.43))
    await bild(art+"-schatten",Vector3(1.,0.74,0.43))
    await bild(art+"-nacht",Vector3(1.,0.74,0.43),1.,true)
    haus.queue_free()
    await get_tree().process_frame

func wagen():
  var glb=GLTFDocument.new()
  var daten=GLTFState.new()
  var pfad=ProjectSettings.globalize_path("res://../../godot/leute/")
  # Use raw textures without importing the game's project.
  var ziel=ProjectSettings.globalize_path("res://aus/")
  for datei in ["mann.png","mann_n.png","frau.png","frau_n.png"]:
    DirAccess.copy_absolute(pfad+datei,ziel+datei)
  var status=glb.append_from_buffer(FileAccess.get_file_as_bytes(pfad+"leute.glb"),ziel,daten)
  assert(status==OK)
  var leute=glb.generate_scene(daten)
  add_child(leute)
  var mann=StandardMaterial3D.new()
  mann.albedo_texture=ImageTexture.create_from_image(Image.load_from_file(pfad+"mann.png"))
  for teil in leute.find_children("*","MeshInstance3D",true,false):
    teil.visible=teil.name=="mann0_0"
    teil.material_override=mann
  var spieler=leute.find_children("*","AnimationPlayer",true,false)[0]
  spieler.play("mann_stehen")
  spieler.seek(0.1,true)
  spieler.pause()
  for art in ["Handkarren","Ochsenkarren","Haendlerwagen"]:
    var karre=laden(art)
    leute.position=Vector3(0.,0.,1.37 if art=="Handkarren" else 2.01)
    leute.rotation.y=1.48
    ort=Vector3(0.,1.05,0.06)
    abstand=4.37 if art=="Handkarren" else 5.84
    await bild(art+"-mass",Vector3(1.,0.163,0.224))
    karre.queue_free()
    await get_tree().process_frame

func hof():
  for art in ["Burg0","Burg1","Burg2","Burg3","Burg4"]:
    var haus=laden(art)
    ort=Vector3(0.,0.82,4.14)
    abstand=13.94
    await bild(art+"-hof",Vector3(0.,1.96,1.))
    for i in 4:
      var achse=Vector3.BACK.rotated(Vector3.UP,i*PI/2.)
      ort=Vector3(0.,0.9,5.04)
      abstand=5.28 if i!=2 else 4.43
      await bild(art+"-innen"+str(i),achse+Vector3.UP*1.065)
    haus.queue_free()
    await get_tree().process_frame
  laden("Marktplatz")
  for p in [Vector3(-7.55,1.69,5.96),Vector3(5.96,1.09,7.76),Vector3(-5.66,0.51,-8.14)]:
    ort=p
    abstand=5.96 if p.x<0. else 4.67
    await bild("Rand"+str(int(p.x)),Vector3(-0.49,0.49,1.))

func platten():
  for art in ["Saat4","Gaestekammer","Wohnhaus","Keller"]:
    var haus=laden(art)
    if art=="Keller":
      ort=Vector3(0.,1.24,0.)
      abstand=8.
    else:
      ort=Vector3(0.,6.62,1.96) if art=="Saat4" else Vector3(1.69,4.92 if art=="Gaestekammer" else 6.43,0.44)
      abstand=7.6
    var winkel=0. if art in ["Saat4","Keller"] else PI/2.
    for i in 3:
      await bild(art+"-platte"+str(i),[Vector3(0.13,0.57,1.),Vector3(0.18,2.1,1.),Vector3(0.78,0.13,1.)][i].rotated(Vector3.UP,winkel))
    haus.queue_free()
    await get_tree().process_frame

func details():
  for art in ["Muehle","Saege","Schmiede","Steinbruch","Wachturm","Vorposten","Bauernhof","Uferhaus","Ochsenstall","Weide"]:
    var haus=laden(art)
    var mass=JSON.parse_string(FileAccess.get_file_as_string("res://aus/"+art+".json")).mass
    if art in ["Bauernhof","Uferhaus","Ochsenstall","Weide"]:
      grund.position.y=0.007
      ort=Vector3(mass[0]*0.43,3.8,mass[1]*0.394)
      if art=="Weide": ort=Vector3(-1.,2.83,-2.74)
      if art=="Ochsenstall": ort.y=3.12
      abstand=6.5
      await bild(art+"-saum",Vector3(1.,0.38,0.84))
      if art=="Bauernhof":
        ort=Vector3(0.,3.55,0.)
        abstand=18.55
        for schritt in [71,73,78,84,89,93,100]:
          await bild("Reet"+str(schritt),Vector3(1.,0.672,0.53),schritt*0.01)
    else:
      grund.position.y=-0.38
      ort=Vector3(0.,0.48,mass[1]*0.315)
      abstand=mass[0]*1.18
      await bild(art+"-rand",Vector3(0.58,0.478,1.))
    haus.queue_free()
    await get_tree().process_frame

func rundgang(arten):
  for art in arten:
    var daten=JSON.parse_string(FileAccess.get_file_as_string("res://aus/"+art+".json"))
    var mass=daten.mass
    var burg=art.begins_with("Burg")
    var karre=art in ["Handkarren","Ochsenkarren","Haendlerwagen"]
    grund.position.y=-0.38 if art in ["Muehle","Steinbruch","Saege","Schmiede","Wachturm","Vorposten"] else 0.007
    var haus=laden(art)
    var hoch=0.
    for teil in [haus]+haus.find_children("*","MeshInstance3D",true,false):
      if teil is MeshInstance3D and not ausstattung.is_ancestor_of(teil):
        hoch=max(hoch,teil.get_aabb().end.y)
    for i in 4:
      var achse=Vector3.BACK.rotated(Vector3.UP,i*PI/2.)
      ort=achse*mass[1-i%2]*(0.17 if burg else 0.36)+Vector3.UP*(1.63 if burg else clamp(hoch*0.35,0.82,3.8))
      if art=="Marktplatz": ort=Vector3.UP*0.87+achse*5.
      abstand=8.0 if burg or art=="Marktplatz" else (4.9 if karre else 7.)
      await bild(art+"-nah"+str(i),achse+Vector3.UP*(0.47 if burg or art=="Marktplatz" else 0.17))
      ort=Vector3.UP*hoch*(0.21 if burg else 0.39)
      abstand=max(max(mass[0],mass[1])*1.66,hoch*1.77)+0.23*hoch
      if burg: abstand=42.
      await bild(art+"-spiel"+str(i),achse.rotated(Vector3.UP,0.41)+Vector3.UP*(1.43 if burg else 0.86))
    haus.queue_free()
    await get_tree().process_frame
    haus=laden(art+"-fern")
    await bild(art+"-weit",Vector3(0.434,0.935,1.))
    haus.queue_free()
    await get_tree().process_frame

func rundum(arten, probe:bool):
  for art in arten:
    var daten=JSON.parse_string(FileAccess.get_file_as_string("res://aus/"+art+".json"))
    var haus=laden(art)
    var hoch=0.
    for teil in [haus]+haus.find_children("*","MeshInstance3D",true,false):
      if teil is MeshInstance3D and not ausstattung.is_ancestor_of(teil):
        hoch=max(hoch,teil.get_aabb().end.y)
    for i in (1 if probe else 4):
      var achse=Vector3.BACK.rotated(Vector3.UP,i*PI/2.)
      for weit in [8,40]:
        var nah=weit==8
        abstand=weit
        kamera.fov=49. if nah else (45. if art=="Burg" else 30.)
        ort=Vector3.UP*(clamp(hoch*0.41,1.31,4.2) if nah else hoch*0.39)
        if nah: ort+=achse*(daten.mass[1-i%2]*0.43)
        var richtung=achse.rotated(Vector3.UP,0.275)+Vector3.UP*(0.39 if nah else 0.79)
        for zeit in (["Tag"] if probe else ["Tag","Nacht","Winter"]):
          for m in stoffe.values():
            if m.shader==preload("res://stoff.gdshader"): m.set_shader_parameter("winter",zeit=="Winter")
          grund.material_override.albedo_color=Color("f5faff") if zeit=="Winter" else Color("baab77")
          await bild("%s-%s-%d-%d" % [art,zeit,weit,i],richtung,1.,zeit=="Nacht")
    haus.queue_free()
    await get_tree().process_frame

# The church part by part, half done and done, from the lane, from behind and from above.
func kirche(was:Array):
  var winkel={"v":Vector3(.55,.42,1.),"h":Vector3(-.75,.5,-1.),"s":Vector3(1.,.35,.1),"o":Vector3(.3,1.6,.6),"f":Vector3(0.,.12,1.)}
  for w in was:
    var t=w.split(":")
    modell=laden(t[0])
    if t[0].begins_with("Kirche") and not t[0].ends_with("6"): setze("Tretrad",Vector3(5.95,0.,7.3))
    var stand=float(t[2])
    ort=Vector3(float(t[4]),float(t[5]),float(t[6])) if t.size()>4 else Vector3(0.,7.5,0.)
    abstand=float(t[3])
    await bild("k-"+t[0]+"-"+t[1]+"-"+t[2].replace(".",""),winkel[t[1]],stand,t.size()>7)
    for k in get_children(): if k.name!="" and k is Node3D and k!=kamera and k!=sonne and k!=grund: k.queue_free()
    await get_tree().process_frame

func _ready():
  add_child(kamera)
  kamera.fov=39.
  add_child(sonne)
  sonne.rotation_degrees=Vector3(-48,-34,0)
  sonne.shadow_enabled=true
  sonne.directional_shadow_max_distance=94.
  sonne.shadow_bias=0.033
  sonne.shadow_normal_bias=0.65
  umgebung.background_mode=Environment.BG_COLOR
  umgebung.background_color=Color("accbdc")
  umgebung.ambient_light_source=Environment.AMBIENT_SOURCE_COLOR
  umgebung.ssao_enabled=true
  umgebung.ssao_radius=0.69
  umgebung.ssao_intensity=3.0
  umgebung.ssao_power=1.6
  umgebung.tonemap_mode=Environment.TONE_MAPPER_FILMIC
  umgebung.tonemap_exposure=1.04
  kamera.environment=umgebung
  grund.mesh=PlaneMesh.new()
  grund.mesh.size=Vector2(1100,1100)
  var boden:=StandardMaterial3D.new()
  boden.albedo_color=Color("baab77")
  boden.albedo_texture=textur("erde")
  boden.uv1_scale=Vector3(445,445,445)
  grund.material_override=boden
  grund.position.y=0.007
  add_child(grund)
  var arten=OS.get_cmdline_user_args()
  if arten.has("--rundum") or arten.has("--front"):
    await rundum(arten.slice(1),arten.has("--front"))
    get_tree().quit()
    return
  if arten.has("--zeichen"):
    # Cut out on nothing, the raw picture for a sign on the panel.
    grund.hide()
    get_viewport().transparent_bg=true
    umgebung.background_mode=Environment.BG_CLEAR_COLOR
    kamera.fov=24.
    for art in arten.slice(1):
      modell=laden(art)
      var kasten=AABB()
      for teil in [modell]+modell.find_children("*","MeshInstance3D",true,false):
        if teil is MeshInstance3D and not ausstattung.is_ancestor_of(teil): kasten=kasten.merge(teil.get_aabb())
      ort=Vector3(0.,kasten.end.y*0.5,0.)
      abstand=max(kasten.end.y,max(kasten.size.x,kasten.size.z*.9))*3.2
      await bild(art+"-zeichen",Vector3(0.42,0.36,1.))
      modell.queue_free()
      await get_tree().process_frame
    get_tree().quit()
    return
  if arten.has("--platten"):
    await platten()
    get_tree().quit()
    return
  if arten.has("--details"):
    await details()
    get_tree().quit()
    return
  if arten.has("--kirche"):
    await kirche(arten.slice(1))
    get_tree().quit()
    return
  if arten.has("--wagen"):
    await wagen()
    get_tree().quit()
    return
  if arten.has("--hof"):
    await hof()
    get_tree().quit()
    return
  if arten.has("--rundgang"):
    await rundgang(arten.slice(1))
    get_tree().quit()
    return
  if arten.has("--dach"):
    await dachprobe()
    get_tree().quit()
    return
  if arten.has("--lager"):
    await lager()
    get_tree().quit()
    return
  if arten.has("--spuren"):
    modell=laden("Spuren")
    kamera.fov=30.
    abstand=9.
    for i in 6:
      ort=Vector3(-3.4+6.8*(i%2),[1.35,.4,.3][i/2],[-4.,-1.,3.][i/2])
      await bild("Spuren-"+str(i),Vector3(.1,.45 if i>1 else .12,1.))
    get_tree().quit()
    return
  if arten.has("--fest"):
    await fest()
    get_tree().quit()
    return
  if arten.has("--bauplatz"):
    await bauplatz()
    get_tree().quit()
    return
  var auge=arten.has("--auge")
  if auge: arten.remove_at(arten.find("--auge"))
  var probe=arten.has("--probe")
  if probe: arten.remove_at(arten.find("--probe"))
  var nur_fern=arten.has("--fern")
  if nur_fern: arten.remove_at(arten.find("--fern"))
  if arten.is_empty() and (probe or auge):
    for datei in DirAccess.get_files_at("res://aus"):
      if datei.ends_with(".glb") and not datei.ends_with("-fern.glb") and not datei.ends_with("-leiter.glb"):
        arten.append(datei.get_basename())
  if arten.is_empty(): arten=["Wohnhaus","Lager","Forsthuette","Holzfaeller","Saege","Uferhaus","Fischer","Burg"]
  for art in arten:
    modell=laden(art)
    if not modell:
      get_tree().quit(1)
      return
    if auge:
      var daten=JSON.parse_string(FileAccess.get_file_as_string("res://aus/"+art+".json"))
      var mass=daten.mass
      kamera.fov=52.
      for i in 4:
        var achse=Vector3.BACK.rotated(Vector3.UP,i*PI/2.)
        var hoehe=clamp(modell.get_aabb().size.y*0.37,0.78,3.2) if modell is MeshInstance3D else 2.4
        ort=achse*mass[1-i%2]*0.5+Vector3.UP*hoehe
        var blick=achse*6.+Vector3.UP*(1.63-hoehe)
        abstand=blick.length()
        for nacht in [false,true]:
          await bild(art+("-nacht" if nacht else "-auge")+str(i),blick,1.,nacht)
      kamera.fov=39.
      if not probe:
        modell.queue_free()
        await get_tree().process_frame
        continue
    if probe:
      var kasten=AABB()
      for teil in [modell]+modell.find_children("*","MeshInstance3D",true,false):
        if teil is MeshInstance3D and not ausstattung.is_ancestor_of(teil):
          kasten=kasten.merge(teil.get_aabb())
      var mass=kasten.size
      ort=kasten.get_center()
      ort.y=kasten.end.y*0.43
      abstand=max(max(mass.x,mass.z)*1.78,mass.y*1.86)+min(mass.y,mass.z)*0.37
      kamera.near=min(0.1,abstand*0.05)
      var v=Vector3(0.56,0.65,1.0)
      await bild(art+"-v",v)
      await bild(art+"-l",Vector3(-1.,0.38,0.57))
      await bild(art+"-r",Vector3(0.36,0.7,-1.))
      for f in [30,60,90]: await bild(art+"-"+str(f),v,f/100.)
      modell.queue_free()
      await get_tree().process_frame
      continue
    var burg=art.begins_with("Burg")
    var klein=art in ["Holzfaeller","Saege","Fischer"]
    ort=Vector3.UP*(7.1 if burg else (1.45 if klein else 2.71))
    abstand=46. if burg else (11.8 if klein else 18.4)
    grund.material_override.albedo_color=Color("538da1") if art=="Fischer" else Color("baab77")
    var vorne=Vector3(0.59,0.49,1.)
    var nah_gut=ausstattung
    modell.visible=false
    var fern=laden(art+"-fern")
    await bild(art+"-fern",vorne)
    fern.queue_free()
    if nur_fern:
      modell.queue_free()
      await get_tree().process_frame
      continue
    modell.visible=true
    ausstattung=nah_gut
    await bild(art,vorne)
    await bild(art+"-abend",vorne,1.,true)
    for i in 4:
      await bild(art+"-seite"+str(i),Vector3(0,0.21,1).rotated(Vector3.UP,PI*i/2.))
    for f in [15,35,55,75,100]:
      await bild(art+"-bau"+str(f),Vector3(-0.74,0.55,1.),f/100.)
    ort=Vector3(0.,1.4 if klein else 2.15,12.5 if burg else (1.7 if klein else (3.0 if art in ["Forsthuette","Uferhaus"] else 4.0)))
    abstand=5.9
    await bild(art+"-wand",Vector3(0.42,0.085,1.))
    modell.queue_free()
    await get_tree().process_frame
  if not auge and not probe and not nur_fern and "Forsthuette" in arten:
    grund.material_override.albedo_color=Color("baab77")
    var haus=laden("Forsthuette")
    var links=laden("Saege")
    var rechts=laden("Holzfaeller")
    links.position=Vector3(-6.02,0.,0.9)
    rechts.position=Vector3(6.02,0.,1.4)
    ort=Vector3(0.,2.44,0.)
    abstand=21.4
    await bild("Forsthof",Vector3(0.22,0.53,1.))
    haus.queue_free()
    links.queue_free()
    rechts.queue_free()
    await get_tree().process_frame
  if not auge and not probe and not nur_fern and "Uferhaus" in arten:
    var haus=laden("Uferhaus")
    haus.rotation.y=PI
    var steg=laden("Fischer")
    steg.position.z=6.5
    var wasser=MeshInstance3D.new()
    wasser.mesh=PlaneMesh.new()
    wasser.mesh.size=Vector2(120.,80.)
    wasser.position=Vector3(0.,0.1,42.85)
    var see=StandardMaterial3D.new()
    see.albedo_color=Color("478599")
    wasser.material_override=see
    add_child(wasser)
    ort=Vector3(0.,1.6,3.)
    abstand=19.
    await bild("Fischerei",Vector3(-0.88,0.61,1.))
  get_tree().quit()
