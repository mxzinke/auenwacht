extends "res://schau.gd"

# All goods and tools side by side under the shader of the game:  -- waren|geraete|NAME[,NAME] ...
# WEIT distance factor, NACHT=1, NASS, SCHNEE, ZIEL folder, GLB another folder of shapes.
func lagen(datei: String) -> Texture2DArray:
  var b := Image.load_from_file(ProjectSettings.globalize_path("res://")+"../../godot/stoffe/"+datei+".png")
  var liste: Array[Image] = []
  for i in b.get_height()/256:
    var l := b.get_region(Rect2i(0,i*256,256,256))
    l.generate_mipmaps()
    liste.append(l)
  var t := Texture2DArray.new()
  t.create_from_images(liste)
  return t

func reihe() -> void:
  var ziel := OS.get_environment("ZIEL")
  if ziel: aus=ziel+"/"
  if OS.get_environment("GLB"): pfad=OS.get_environment("GLB")+"/"
  var stoff := ShaderMaterial.new()
  stoff.shader = Shader.new()
  var wert := func(name): return float(OS.get_environment(name)) if OS.get_environment(name) else 0.
  var nacht: bool = wert.call("NACHT")>0.
  for g in [["tageslicht",0. if nacht else 1.],["schnee",wert.call("SCHNEE")],["nass",wert.call("NASS")]]:
    RenderingServer.global_shader_parameter_add(g[0],RenderingServer.GLOBAL_VAR_TYPE_FLOAT,g[1])
  RenderingServer.global_shader_parameter_add("sonnenlicht",RenderingServer.GLOBAL_VAR_TYPE_VEC3,Vector3(3,5,4).normalized())
  stoff.shader.code = FileAccess.get_file_as_string(ProjectSettings.globalize_path("res://")+"../../godot/shader/ding.gdshader")
  if not OS.get_environment("ALT"):
    stoff.set_shader_parameter("bild",lagen("ding"))
    stoff.set_shader_parameter("relief",lagen("ding_n"))
  var alle := {}
  for datei in ["geraete","waren"]:
    var doc := GLTFDocument.new()
    var state := GLTFState.new()
    # 8 asks for tangents.
    doc.append_from_file(pfad+datei+".glb",state,8)
    var szene := doc.generate_scene(state)
    for m in szene.find_children("*","MeshInstance3D",true,false):
      if m.mesh.surface_get_material(0).resource_name=="Ding": m.material_override=stoff
      alle[datei+"/"+m.name]=m
    root.add_child(szene)
  kamera.projection=Camera3D.PROJECTION_PERSPECTIVE
  kamera.fov=30.
  kamera.environment.tonemap_mode=Environment.TONE_MAPPER_FILMIC
  for l in root.find_children("*","DirectionalLight3D",true,false): l.light_energy*=.12 if nacht else .5
  if nacht: kamera.environment.ambient_light_energy=.2
  for gruppe in OS.get_cmdline_user_args():
    var namen := []
    for k in alle:
      alle[k].visible=false
      if gruppe==k.get_slice("/",0) or k.get_slice("/",1) in gruppe.split(","): namen.append(k)
    var spalten := mini(namen.size(),ceili(sqrt(namen.size()*1.9)))
    var mass := 0.
    for k in namen: mass=maxf(mass,minf(alle[k].mesh.get_aabb().size.length(),.62))
    for i in namen.size():
      var m: MeshInstance3D=alle[namen[i]]
      m.visible=true
      m.transform=Transform3D.IDENTITY
      var box: AABB=m.mesh.get_aabb()
      # Long tools lean back and shrink into their field.
      var f:=minf(1.,mass*1.25/box.size.length())
      var b:=Basis.from_scale(Vector3.ONE*f)
      if box.size.y>.7: b=Basis(Vector3.RIGHT,-1.)*Basis(Vector3.BACK,.7)*b
      if box.size.x>1. or box.size.z>1.: b=Basis(Vector3.UP,.5)*b
      var ort:=Vector3((i%spalten-(spalten-1)*.5)*mass*1.12,0,(i/spalten)*mass*1.25)
      var neu: AABB=Transform3D(b,Vector3.ZERO)*box
      m.transform=Transform3D(b,ort-neu.get_center()*Vector3(1,0,1)-Vector3.UP*neu.position.y)
    var zeilen := ceili(float(namen.size())/spalten)
    var mitte := Vector3(0,.1,(zeilen-1)*.5*mass*1.25)
    var weit := maxf(spalten*mass*1.12/(2*tan(deg_to_rad(15.))*1.62),zeilen*mass*1.25/(2*tan(deg_to_rad(15.))*1.15))
    if wert.call("WEIT")>0: weit*=wert.call("WEIT")
    kamera.look_at_from_position(mitte+Vector3(0,.8,1).normalized()*(weit+.25),mitte)
    for i in 3: await RenderingServer.frame_post_draw
    root.get_texture().get_image().save_png(aus+"dinge-"+gruppe.replace(",","_")+".png")
  leute.free()
  werkzeug.free()
  quit()
