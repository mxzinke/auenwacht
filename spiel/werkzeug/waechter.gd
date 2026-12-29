extends SceneTree
# For waechterbild.py. Seek the actual patrol clips independently of the clock and the simulation.
const ZAHL := 48
const HOCH := 256
const SCHRITT := "mann_wachgang"
const RAST := "mann_wache_stehen"
var ordner := OS.get_cmdline_user_args()[0]
var mann: Node3D
var gestell: Skeleton3D
var spieler: AnimationPlayer
var auge: Camera3D
var werkzeug := []
var messung := []
var tafel := Image.create_empty(HOCH * 4, HOCH * 12, false, Image.FORMAT_RGBA8)

func _initialize():
    aufnahme.call_deferred()

func griff(g) -> Transform3D:
    var q = g.drehung
    var p = g.ort
    return Transform3D(Basis(Quaternion(q[0], q[1], q[2], q[3])), Vector3(p[0], p[1], p[2]))

# At title size the ordinary shaft is thinner than a single pixel. Keep the iron point
# and fit a slightly stouter length of ash into the same socket.
func schaefte(spiess):
    var stock := MeshInstance3D.new()
    var holz := CylinderMesh.new()
    holz.top_radius = .027
    holz.bottom_radius = .031
    holz.height = 1.89
    var stoff := StandardMaterial3D.new()
    stoff.albedo_color = Color(.86, .64, .37)
    holz.material = stoff
    stock.mesh = holz
    stock.position.y = .297
    spiess.add_child(stock)

func aufnahme():
    root.transparent_bg = true
    root.msaa_3d = Viewport.MSAA_4X
    var welt := Environment.new()
    welt.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
    welt.ambient_light_color = Color(.76, .83, 1)
    welt.ambient_light_energy = .42
    auge = Camera3D.new()
    auge.environment = welt
    auge.projection = Camera3D.PROJECTION_ORTHOGONAL
    auge.size = 2.8
    root.add_child(auge)
    auge.position = Vector3(.308, .687, -.9514) * 8.
    auge.look_at(Vector3.ZERO)
    auge.position += auge.basis.y * 1.18
    var licht := DirectionalLight3D.new()
    licht.rotation = Vector3(-1., .48, .1)
    licht.light_color = Color(.85, .91, 1.)
    licht.light_energy = .78
    root.add_child(licht)
    mann = load("res://leute/leute.glb").instantiate()
    for teil in mann.find_children("*", "MeshInstance3D", true, false):
        teil.visible = teil.name in ["mann_wache_0", "mann_hut_wache_0", "mann_h2_0"]
    for s in mann.find_children("*", "Skeleton3D", true, false):
        if s.find_bone("mann_hand_l") != -1:
            gestell = s
            break
    root.add_child(mann)
    spieler = mann.find_children("*", "AnimationPlayer", true, false)[0]
    spieler.callback_mode_process = AnimationMixer.ANIMATION_CALLBACK_MODE_PROCESS_MANUAL
    var clips = JSON.parse_string(FileAccess.get_file_as_string("res://leute/clips.json")).clips
    var dinge = load("res://leute/geraete.glb").instantiate()
    for paar in [[clips[SCHRITT], clips[RAST]], [clips[SCHRITT].zusatz, clips[RAST].zusatz]]:
        var g = paar[0]
        var ding = dinge.find_child(g.geraet, true, false).duplicate()
        if g.geraet == "spiess":
            schaefte(ding)
        root.add_child(ding)
        werkzeug.append([ding, gestell.find_bone(g.knochen), griff(g), griff(paar[1])])
    dinge.free()
    # Six rows walking, then a half-stride with a quiet breath in the middle.
    # Blend on the skeleton before rendering, never between two images of the legs.
    for i in ZAHL * 2:
        var halt := clampf(minf(i - 47., 95. - i) / 12., 0., 1.)
        var phase := i if i < ZAHL else i - 47 - clampi(i - 59, 0, 24)
        spieler.play(SCHRITT)
        spieler.seek(clips[SCHRITT].dauer * phase / ZAHL, true)
        if halt > 0.:
            var posen := []
            for j in gestell.get_bone_count():
                posen.append(gestell.get_bone_pose(j))
            spieler.play(RAST)
            spieler.seek(clips[RAST].dauer * clampi(i - 60, 0, 24) / 24., true)
            for j in gestell.get_bone_count():
                gestell.set_bone_pose(j, posen[j].interpolate_with(gestell.get_bone_pose(j), halt))
        gestell.force_update_all_bone_transforms()
        # His standing pose is slightly wider. Keep his planted left toe fixed as
        # his weight moves across it. The travel along Z is measured in waechterbild.py.
        if i >= ZAHL:
            var toe := gestell.get_bone_global_pose(gestell.find_bone("mann_toes_l")).origin
            mann.position = Vector3(messung[12].toes_l[0] - toe.x, messung[12].toes_l[1] - toe.y, 0)
        for w in werkzeug:
            w[0].transform = gestell.global_transform * gestell.get_bone_global_pose(w[1]) * w[2].interpolate_with(w[3], halt)
        var zeile := {}
        for name in ["foot_l", "foot_r", "toes_l", "toes_r", "pelvis"]:
            var v := gestell.global_transform * gestell.get_bone_global_pose(gestell.find_bone("mann_" + name)).origin
            zeile[name] = [v.x, v.y, v.z]
        var lampe: Vector3 = werkzeug[1][0].transform * Vector3(0, -.24, 0)
        zeile["flamme"] = [lampe.dot(auge.basis.x), lampe.dot(auge.basis.y)]
        messung.append(zeile)
        await RenderingServer.frame_post_draw
        var bild = root.get_texture().get_image()
        bild.convert(Image.FORMAT_RGBA8)
        bild.fix_alpha_edges()
        bild.resize(HOCH / 2, HOCH, Image.INTERPOLATE_LANCZOS)
        tafel.blit_rect(bild, Rect2i(0, 0, HOCH / 2, HOCH), Vector2i((i % 8) * HOCH / 2, (i / 8) * HOCH))
    tafel.save_png(ordner + "/gang.png")
    FileAccess.open(ordner + "/gang.json", FileAccess.WRITE).store_string(JSON.stringify(messung))
    quit()
