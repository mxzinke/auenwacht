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
      setze("Stand"+str(sorte),Vector3(p[0],p[1],p[2]),stelle[2])
      sorte+=1
  setze("Buehne",Vector3(0.35,0.044,-8.25))
  setze("Maibaum",Vector3(3.57,0.044,-2.62))
  setze("Fasstisch",Vector3(-3.78,0.044,-2.93))
  setze("Fasstisch",Vector3(-2.51,0.044,1.14))
  setze("Marktglocke",Vector3(-1.51,0.044,6.52))
  setze("Marktfaehnchen",Vector3(1.09,0.044,6.91))
  setze("Lichterkette",Vector3(0.,0.044,3.54))
  setze("Lichterkette",Vector3(0.,0.044,-4.04))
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
  if arten.has("--dach"):
    await dachprobe()
    get_tree().quit()
    return
  if arten.has("--lager"):
    await lager()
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
