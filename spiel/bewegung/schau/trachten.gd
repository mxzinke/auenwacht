extends SceneTree
# Clothes from close by, in any movement, with the shader of the game:  see trachten.sh

func _initialize() -> void:
  var w := OS.get_cmdline_user_args()
  var breit := int(w[2])
  var hoch := int(w[3])
  var doc := GLTFDocument.new()
  var state := GLTFState.new()
  doc.append_from_file(OS.get_environment("GLB"), state)
  var leute: Node3D = doc.generate_scene(state, 60, false, false)
  root.add_child(leute)
  root.size = Vector2i(breit, hoch)
  var k := Camera3D.new()
  k.fov = 24
  root.add_child(k)
  var u := Environment.new()
  u.background_mode = Environment.BG_COLOR
  u.background_color = Color(.36,.40,.42)
  u.tonemap_mode = Environment.TONE_MAPPER_AGX
  u.tonemap_exposure = 1.1
  k.environment = u
  var l := DirectionalLight3D.new()
  root.add_child(l)
  var sonne := Vector3(.5,.7,.5).normalized()
  l.look_at_from_position(sonne*5, Vector3.ZERO)
  l.light_color = Color(1,.9,.75)
  l.light_energy = 2.6
  l.shadow_enabled = true
  l.shadow_bias = .03
  l.directional_shadow_max_distance = 14
  # The sky, evenly blue above and warm from the ground.
  for c in 3:
    var hell: float = [.42,.48,.56][c]
    RenderingServer.global_shader_parameter_set("himmel_"+["r","g","b"][c], Projection(Vector4(0,0,0,0),Vector4(0,0,0,hell*.35),Vector4(0,0,0,0),Vector4(0,hell*.35,0,hell)))
  RenderingServer.global_shader_parameter_set("sonnenlicht", sonne)
  RenderingServer.global_shader_parameter_set("tageslicht", 1.)
  if OS.get_environment("WIND"):
    var v := OS.get_environment("WIND").split_floats(",")
    RenderingServer.global_shader_parameter_set("wind", Vector2(v[0],v[1]))
  # A second file brings the clothes, the first one the movements.
  if OS.get_environment("NEU"):
    doc = GLTFDocument.new()
    state = GLTFState.new()
    doc.append_from_file(OS.get_environment("NEU"), state)
    var neu: Node3D = doc.generate_scene(state, 60, false, false)
    for m in leute.find_children("*","MeshInstance3D",true,false): m.free()
    for m in neu.find_children("*","MeshInstance3D",true,false):
      var gestell: Skeleton3D = null
      for g in leute.find_children("*","Skeleton3D",true,false):
        if g.find_bone(String(m.name).get_slice("_",0).rstrip("0123456789")+"_root")>=0: gestell = g
      m.get_parent().remove_child(m)
      gestell.add_child(m)
      m.skeleton = NodePath("..")
    neu.free()
  var stoff := ShaderMaterial.new()
  stoff.shader = load("res://shader/kleid.gdshader")
  var netze := leute.find_children("*","MeshInstance3D",true,false)
  var alt: BaseMaterial3D = netze[0].mesh.surface_get_material(0)
  stoff.set_shader_parameter("tuch", alt.albedo_texture)
  stoff.set_shader_parameter("relief", alt.normal_texture)
  for m in netze: m.material_override = stoff
  var spieler: AnimationPlayer = leute.find_children("*","AnimationPlayer",true,false)[0]
  spieler.callback_mode_process = AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL
  var spalten := int(w[1])
  var teile := w.slice(4)
  var blatt := Image.create_empty(spalten*breit, ceili(teile.size()/float(spalten))*hoch, false, Image.FORMAT_RGB8)
  for i in teile.size():
    var t: PackedStringArray = teile[i].split(":")
    var stufe := t[6] if t.size()>6 else "0"
    var an: Array = Array(t[5].split("+")).map(func(x): return x+"_"+stufe)
    for m in netze:
      m.visible = m.name in an
      m.set_instance_shader_parameter("trieft", float(OS.get_environment("NASS")) if OS.get_environment("NASS") else 0.)
      if m.visible: an.erase(String(m.name))
    if an: print("fehlt ", an)
    var a := spieler.get_animation(t[0])
    spieler.play(t[0])
    spieler.seek(a.length*float(t[1]), true)
    var dreh := deg_to_rad(float(t[2]))
    var z := Vector3(0,float(t[4]),0)
    var neig := float(OS.get_environment("NEIG")) if OS.get_environment("NEIG") else .12
    k.look_at_from_position(z+Vector3(sin(dreh)*cos(neig),sin(neig),cos(dreh)*cos(neig))*float(t[3]), z)
    for n in 2: await process_frame
    await RenderingServer.frame_post_draw
    var bild := root.get_texture().get_image()
    bild.convert(Image.FORMAT_RGB8)
    blatt.blit_rect(bild, Rect2i(0,0,breit,hoch), Vector2i(i%spalten*breit, i/spalten*hoch))
  blatt.save_jpg(w[0], .93)
  quit()
