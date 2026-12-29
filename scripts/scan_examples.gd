extends RefCounted

const Samples = preload("res://scripts/scan_samples.gd")
const SETTINGS := "user://scanner.cfg"
var enabled := false
var images: Array[Image] = []
var current: Image
var recognized := ""
var rotations := PackedInt32Array([0, 0, 0, 0, 0, 0])


func _init() -> void:
	images.resize(6)
	var settings := ConfigFile.new()
	if settings.load(SETTINGS) == OK:
		enabled = settings.get_value("scan", "collect", false)


func toggle() -> void:
	enabled = not enabled
	var settings := ConfigFile.new()
	settings.set_value("scan", "collect", enabled)
	settings.save(SETTINGS)
	current = null
	images.fill(null)


func accept(face: int) -> void:
	if enabled:
		var margin := roundi(current.get_width() * (1.0 - Samples.GRID) / 2)
		var rect := Rect2i(Vector2i.ZERO, current.get_size()).grow(-margin)
		images[face] = current.get_region(rect)
	current = null


func save(path: String, scans: Array[PackedColorArray], reviewed: String, valid: bool) -> Error:
	var side := roundi(sqrt(scans[0].size()))
	var metadata := {
		"version": 1, "size": side, "face_order": "URFDLB", "valid": valid,
		"recognized": recognized, "reviewed": reviewed, "clockwise_quarter_turns": Array(rotations),
		"samples_srgb": [],
	}
	var files := {}
	for i in 6:
		if images[i] == null:
			return ERR_UNCONFIGURED
		files["URFDLB"[i] + ".png"] = images[i].save_png_to_buffer()
		for sample in scans[i]:
			metadata.samples_srgb.append(sample.to_html(false))
	files["scan.json"] = JSON.stringify(metadata, "  ").to_utf8_buffer()
	# ZIP needs seekable output. Android document providers may only support streaming.
	var temp := FileAccess.create_temp(FileAccess.WRITE, "cube", "zip")
	if temp == null:
		return FileAccess.get_open_error()
	var tmp_path := temp.get_path_absolute()
	temp.close()
	var zip := ZIPPacker.new()
	var error := zip.open(tmp_path)
	if error != OK:
		return error
	for name in files:
		error = zip.start_file(name)
		if error != OK:
			break
		error = zip.write_file(files[name])
		var end_error := zip.close_file()
		if error == OK:
			error = end_error
		if error != OK:
			break
	var close_error := zip.close()
	if error != OK or close_error != OK:
		return FAILED
	var bytes := FileAccess.get_file_as_bytes(tmp_path)
	if bytes.is_empty():
		return ERR_FILE_CANT_READ
	var output := FileAccess.open(path, FileAccess.WRITE)
	if output == null:
		return FileAccess.get_open_error()
	if not output.store_buffer(bytes):
		return ERR_FILE_CANT_WRITE
	output.flush()
	return output.get_error()
