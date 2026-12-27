extends MeshInstance3D

# Resolve both endpoints after the animated attachments have moved.
var gruppe: StringName
var skelett: Skeleton3D
var teile: Array[MeshInstance3D]=[]
var rechts: int
var links: int

func _ready() -> void:
  if not skelett and gruppe in ["fang","brunnen"]:
    skelett=get_parent().get_parent().get_parent() as Skeleton3D
  if skelett:
    var art:=skelett.get_bone_name(0).get_slice("_",0)
    rechts=skelett.find_bone(art+"_eimer_r")
    links=skelett.find_bone(art+"_eimer_l")
  top_level=true
  teile.append(self)
  var anzahl:=4 if gruppe=="brunnen" else 3 if str(gruppe).begins_with("strick_") else 2 if str(gruppe).begins_with("joch_") else 1
  for i in range(1,anzahl):
    var teil:=MeshInstance3D.new()
    teil.mesh=mesh
    teil.top_level=true
    teil.visibility_range_end=45.
    add_child(teil)
    teile.append(teil)
  RenderingServer.frame_pre_draw.connect(spannen)

func stueck(i:int,a:Vector3,b:Vector3,dicke:float)->void:
  var k:=teile[i]
  var v:=b-a
  if v.length_squared()<.0001:
    k.hide()
    return
  var r:=Basis(Quaternion(Vector3.UP,v.normalized()))
  k.global_transform=Transform3D(r*Basis.from_scale(Vector3(dicke,v.length(),dicke)),a)
  k.show()

func punkt(i:int)->Vector3:
  return skelett.to_global(skelett.get_bone_global_pose(i).origin)

func spannen()->void:
  if not is_inside_tree():return
  var wurzel:=get_parent() as Node3D
  if not wurzel.is_visible_in_tree():return
  if gruppe=="brunnen":
    var winde:=skelett.to_global(Vector3(0,1.942,1.53))
    var l:=punkt(links)
    var r:=punkt(rechts)
    stueck(0,wurzel.global_position,winde,1.26)
    stueck(1,winde,l,1.26)
    stueck(2,l,r,1.26)
    stueck(3,r,r-Vector3.UP*.26,1.26)
  elif gruppe in ["angel","fang"]:
    var spitze:=wurzel.to_global(Vector3(0,1.848,.242))
    stueck(0,spitze,punkt(rechts) if gruppe=="fang" else Vector3(spitze.x,.02,spitze.z),.39)
  elif str(gruppe).begins_with("joch_"):
    # From the ends of the yoke along both flanks to the bar of the wagon.
    var joch:=get_tree().get_first_node_in_group(gruppe) as Node3D
    var holz:=joch.get_child(0) as Node3D if joch and joch.get_child_count()>0 else null
    var da:=holz!=null and holz.visible
    for i in range(teile.size()):
      var s:=float(i)*2.-1.
      if da:
        stueck(i,joch.to_global(Vector3(.515*s,.035,-.075)),wurzel.to_global(Vector3(.405*s,.65,.985)),1.25)
      else:
        teile[i].hide()
  else:
    var hand:=get_tree().get_first_node_in_group(gruppe) as Node3D
    if not hand or not hand.is_visible_in_tree():
      hide()
      return
    var anfang:=wurzel.to_global(Vector3(-.34,.005,.02))
    var griff:=hand.global_position
    var ende:=griff
    # A hand held before the body leads the rope round the hip, not through it.
    var k:=hand.get_parent().get_parent() as Skeleton3D
    if k:
      var leib:=k.to_global(k.get_bone_global_pose(k.find_bone(k.get_bone_name(0).get_slice("_",0)+"_pelvis")).origin)
      var vor:=k.global_basis.z.normalized()
      var quer:=k.global_basis.x.normalized()
      var ab:=griff-leib
      if ab.dot(vor)>-.05 and (anfang-leib).dot(vor)<0.:
        ende=leib+quer*(signf(ab.dot(quer))*maxf(.235,absf(ab.dot(quer))))-vor*.03
        ende.y=lerpf(griff.y,leib.y,.35)
    var mitte:=(anfang+ende)*.5-Vector3.UP*clampf(.27-.14*anfang.distance_to(ende),.041,.175)
    stueck(0,anfang,mitte,1.)
    stueck(1,mitte,ende,1.)
    stueck(2,ende,griff,1.)
