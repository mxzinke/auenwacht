@tool
extends EditorPlugin

var _beigabe := Beigabe.new()

func _enter_tree() -> void:
  add_export_plugin(_beigabe)

func _exit_tree() -> void:
  remove_export_plugin(_beigabe)

# The game looks for them in its own parcel under this path. An export filter never sees a folder that begins with a dot.
class Beigabe extends EditorExportPlugin:
  func _get_name() -> String:
    return "Farben"

  func _export_begin(_merkmale: PackedStringArray, _probe: bool, _ziel: String, _art: int) -> void:
    var ordner := OS.get_environment("AUENWACHT_FARBEN")
    if ordner == "":
      return
    var zahl := 0
    var offen: Array[String] = [".godot/shader_cache"]
    while not offen.is_empty():
      var o: String = offen.pop_back()
      for n in DirAccess.get_directories_at(ordner.path_join(o)):
        offen.append(o.path_join(n))
      for n in DirAccess.get_files_at(ordner.path_join(o)):
        add_file("res://".path_join(o).path_join(n), FileAccess.get_file_as_bytes(ordner.path_join(o).path_join(n)), false)
        zahl += 1
    print("FARBEN beigelegt: %d" % zahl)
