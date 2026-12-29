extends SceneTree
# Beasts from close by, any clip, any side:  tierblatt.gd -- OUT.png COLUMNS WIDTH HEIGHT  clip:share:turn:distance[:tilt[:step[:variant[:height[:ahead]]]]] ...
var daten := ProjectSettings.globalize_path("res://ausgabe/daten/")

func _initialize() -> void:
  var w := OS.get_cmdline_user_args()
  var breit := int(w[2])
  var hoch := int(w[3])
  var doc := GLTFDocument.new()
  var state := GLTFState.new()
  doc.append_from_file(daten+"tiere.glb", state)
  var tiere: Node3D = doc.generate_scene(state, 60, false, false)
  root.add_child(tiere)
  root.size = Vector2i(breit, hoch)
  var k := Camera3D.new()
  k.fov = 32
  root.add_child(k)
  var u := Environment.new()
  u.background_mode = Environment.BG_COLOR
  u.background_color = Color(.50,.55,.40)
  u.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
  u.ambient_light_color = Color(.72,.82,1)
  u.ambient_light_energy = .5
  u.tonemap_mode = Environment.TONE_MAPPER_FILMIC
  k.environment = u
  var l := DirectionalLight3D.new()
  root.add_child(l)
  l.look_at_from_position(Vector3(3,5,3), Vector3.ZERO)
  l.light_color = Color(1,.88,.70)
  l.light_energy = 1.15
  l.shadow_enabled = true
  l.shadow_bias = .02
  l.directional_shadow_max_distance = 14
  var boden := MeshInstance3D.new()
  boden.mesh = PlaneMesh.new()
  boden.mesh.size = Vector2(60,60)
  var gras := StandardMaterial3D.new()
  gras.albedo_color = Color(.25,.31,.13)
  boden.material_override = gras
  root.add_child(boden)
  # The coat of fell.gdshader without the light of the valley, which needs the whole game.
  var fell := Shader.new()
  var code := "shader_type spatial; render_mode cull_disabled; uniform sampler2D tuch:source_color,filter_linear_mipmap_anisotropic; uniform sampler2D relief:hint_normal,filter_linear_mipmap_anisotropic; instance uniform vec3 fell=vec3(1.); instance uniform vec3 zeichnung=vec3(1.); instance uniform float scheck=0.;"
  code += "void fragment(){vec4 b=texture(tuch,UV); ROUGHNESS=1.; SPECULAR=0.; ALBEDO=COLOR.a<.5?b.rgb:b.rgb*mix(zeichnung,fell,scheck>0.?smoothstep(scheck,scheck+.1,b.a):b.a); if (COLOR.a<.5) EMISSION=b.rgb*.12; NORMAL_MAP=COLOR.a<.5?vec3(.5,.5,1.):texture(relief,UV).rgb;}"
  fell.code = code
  var spieler: AnimationPlayer = tiere.find_children("*","AnimationPlayer",true,false)[0]
  var netze := tiere.find_children("*","MeshInstance3D",true,false)
  for m in netze:
    var alt: BaseMaterial3D = m.get_active_material(0)
    var s := ShaderMaterial.new()
    s.shader = fell
    s.set_shader_parameter("tuch", alt.albedo_texture)
    s.set_shader_parameter("relief", alt.normal_texture)
    m.material_override = s
    var art: String = m.name.get_slice("_",0)
    var paar: Array = {"ochse":["1,1,1","1,1,1"]}.get(art,["1,1,1","1,1,1"]) if OS.get_environment("NACKT") else {
      "ochse":[".36,.115,.045","1,.95,.88"],"schwein":[".26,.135,.075","1,.9,.82"],"hund":[".62,.33,.14","1,.95,.86"],"fuchs":[".66,.225,.055","1,.97,.92"],"katze":[".46,.36,.27","1,.97,.92"],
      "reh":[".52,.225,.085","1,.95,.86"],"huhn":[".62,.21,.06","1,1,1"],"kraehe":[".42,.43,.46","1,1,1"],"schaf":["1,1,1","1,1,1"]}.get(art,["1,1,1","1,1,1"])
    if art=="hund" and not OS.get_environment("NACKT"):
      paar = {"laufhund":[".40,.165,.072","1,.90,.82"],"hofhund":[".70,.44,.22","1,.95,.86"],"dachshund":[".085,.070,.062","1,.95,.86"],"spitz":[".95,.88,.76","1,1,1"]}.get(m.name.get_slice("_",1),paar)
    m.set_instance_shader_parameter("fell", farbe(paar[0]))
    m.set_instance_shader_parameter("zeichnung", farbe(paar[1]))
    if art=="ochse": m.set_instance_shader_parameter("scheck", float(OS.get_environment("SCHECK")) if OS.get_environment("SCHECK") else .3)
    if OS.get_environment("FELL"):
      m.set_instance_shader_parameter("fell", farbe(OS.get_environment("FELL")))
    if OS.get_environment("ZEICHNUNG"):
      m.set_instance_shader_parameter("zeichnung", farbe(OS.get_environment("ZEICHNUNG")))
  var spalten := int(w[1])
  var teile := w.slice(4)
  var blatt := Image.create_empty(spalten*breit, ceili(teile.size()/float(spalten))*hoch, false, Image.FORMAT_RGB8)
  for i in teile.size():
    var t: PackedStringArray = teile[i].split(":")
    var art := t[0].get_slice("_",0)
    var stufe := t[5] if t.size()>5 else "0"
    var wer := art+"_"+(t[6]+"_" if t.size()>6 and t[6]!="" else "")+stufe
    for m in netze: m.visible = m.name==wer
    var a := spieler.get_animation(t[0])
    if t.size()>=12:
      # Additional columns: previous clip, starting fraction of it, blend duration in seconds.
      spieler.stop()
      spieler.play(t[9])
      spieler.seek(spieler.current_animation_length*float(t[10]),true)
      spieler.play(t[0],float(t[11]))
      # Godot takes the weight at the beginning of each advance.
      var sek := a.length*float(t[1])
      var n := maxi(1,ceili(sek*60))
      for bild in n: spieler.advance(sek/n)
      spieler.advance(0.)
    else:
      spieler.play(t[0])
      spieler.seek(a.length*float(t[1]), true)
    spieler.pause()
    var dreh := deg_to_rad(float(t[2]))
    var weit := float(t[3])
    var neig := float(t[4]) if t.size()>4 else .25
    var h: float = float(t[7]) if t.size()>7 else {"hund":.36,"fuchs":.26,"katze":.2,"schaf":.55,"schwein":.4,"ochse":.95,"reh":.7,"huhn":.2,"hahn":.2,"kraehe":.17}.get(art,.5)
    var z := Vector3(0,h,float(t[8]) if t.size()>8 else 0.)
    k.look_at_from_position(z+Vector3(sin(dreh)*cos(neig),sin(neig),cos(dreh)*cos(neig))*weit, z)
    for n in 2: await process_frame
    await RenderingServer.frame_post_draw
    var bild := root.get_texture().get_image()
    bild.convert(Image.FORMAT_RGB8)
    blatt.blit_rect(bild, Rect2i(0,0,breit,hoch), Vector2i(i%spalten*breit, i/spalten*hoch))
  if w[0].ends_with("jpg"): blatt.save_jpg(w[0], .93)
  else: blatt.save_png(w[0])
  quit()

func farbe(s: String) -> Vector3:
  var f := s.split_floats(",")
  return Vector3(f[0],f[1],f[2])
