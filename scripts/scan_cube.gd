extends RefCounted

# Temporarily project the camera onto the existing puzzle. Material overrides
# leave even a partially painted or previously scrambled cube intact.
const Samples = preload("res://scripts/scan_samples.gd")
const POSES := [
	Basis(Vector3.RIGHT, PI / 2), Basis(Vector3.UP, -PI / 2), Basis.IDENTITY,
	Basis(Vector3.RIGHT, -PI / 2), Basis(Vector3.UP, PI / 2), Basis(Vector3.UP, PI),
]
const PALETTE := [Color.WHITE, Color("f03946"), Color("17c673"),
	Color("ffe342"), Color("ff8a24"), Color("3986ff")]

var cube: Cube
var original: Transform3D
var tiles: Array[MeshInstance3D] = []
var live: Array[ShaderMaterial] = []
var paints: Array[StandardMaterial3D] = []
var active := -1
var motion: Tween
var pulse: Tween


func _init(puzzle: Cube) -> void:
	cube = puzzle
	original = cube.transform
	for color in PALETTE:
		paints.append(_paint(color))
	tiles.resize(6 * cube.size * cube.size)
	for cubie in cube.cubies:
		for face in cubie.get_children():
			if face is Face:
				var pos: Vector3 = cubie.basis * face.position
				var index := Face.position_to_index(cubie.position, pos, cube.size)
				tiles[index] = face.get_node("Mesh")


func _paint(color: Color) -> StandardMaterial3D:
	var material := StandardMaterial3D.new()
	material.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	material.albedo_color = color
	return material


func nearest_face() -> int:
	var nearest := 0
	for i in range(1, 6):
		if (cube.basis * Face.face_directions[i]).z > (cube.basis * Face.face_directions[nearest]).z:
			nearest = i
	return nearest


func show_result(text: String, align: bool) -> void:
	live.clear()
	for i in tiles.size():
		tiles[i].material_override = paints["URFDLB".find(text[i])]
	if align:
		_orient(2)


func clear_marks() -> void:
	if pulse:
		pulse.kill()
	for tile in tiles:
		tile.material_overlay = null


func mark(indices: PackedInt32Array, corrected: bool) -> void:
	clear_marks()
	if indices.is_empty():
		return
	var overlay := ShaderMaterial.new()
	overlay.shader = preload("res://scripts/scan_mark.gdshader")
	overlay.set_shader_parameter("tint", Color("28ff79") if corrected else Color("ffbe14"))
	for i in indices:
		tiles[i].material_overlay = overlay
	pulse = cube.create_tween().set_trans(Tween.TRANS_SINE).set_loops(2 if corrected else 0)
	var duration := 0.32 if corrected else 0.75
	var strength := func(amount: float): overlay.set_shader_parameter("strength", amount)
	var low := 0.0 if corrected else 0.32
	pulse.tween_method(strength, low, 1.0, duration)
	pulse.tween_method(strength, 1.0, low, duration)
	if corrected:
		pulse.finished.connect(clear_marks)


func clear_face(face: int) -> void:
	var area := cube.size * cube.size
	for i in area:
		tiles[face * area + i].material_override = null


func turn_to(face: int, texture: Texture2D) -> void:
	for i in live.size():
		var tile := tiles[active * live.size() + i]
		if tile.material_override == live[i]:
			tile.material_override = null
	live.clear()
	var area := cube.size * cube.size
	var width := Samples.GRID / cube.size
	for i in area:
		var mesh := tiles[face * area + i]
		# Undo any existing layer turns to recover the sticker's own local axes.
		var cubie: Node3D = mesh.get_parent().get_parent()
		var local: Basis = (POSES[face] * cubie.basis).transposed()
		var material := ShaderMaterial.new()
		material.shader = preload("res://scripts/scan_sticker.gdshader")
		material.set_shader_parameter("camera_image", texture)
		var offset := Vector2(i % cube.size, i / cube.size) * width
		material.set_shader_parameter("cell_origin", Vector2.ONE * (1.0 - Samples.GRID) / 2 + offset)
		material.set_shader_parameter("cell_width", width)
		material.set_shader_parameter("right_axis", local * Vector3.RIGHT / Face.DIMENSION_SIZE)
		material.set_shader_parameter("down_axis", local * Vector3.DOWN / Face.DIMENSION_SIZE)
		material.set_shader_parameter("detected", Color.TRANSPARENT)
		mesh.material_override = material
		live.append(material)
	_orient(face)
	motion.tween_method(_fade_camera, 0.0, 1.0, 0.18)


func _orient(face: int) -> void:
	var interrupted := motion != null and motion.is_running()
	if motion:
		motion.kill()
	motion = cube.create_tween().set_trans(Tween.TRANS_SINE).set_ease(Tween.EASE_IN_OUT)
	if not live.is_empty() and ((face == 0 and active == 4) or (face == 3 and active == 0)):
		_turn(2)
	if face != active or interrupted or not cube.basis.orthonormalized().is_equal_approx(POSES[face]):
		_turn(face)
	else:
		motion.tween_interval(0.0)
	active = face


func _fade_camera(amount: float) -> void:
	for material in live:
		material.set_shader_parameter("strength", amount)


func _turn(face: int) -> void:
	var target: Quaternion = POSES[face].get_rotation_quaternion()
	motion.tween_property(cube, "quaternion", target, 0.42 if live.is_empty() else 0.65)


func show_labels(text: String, frozen: bool) -> void:
	for i in live.size():
		if text.is_empty():
			live[i].set_shader_parameter("detected", Color.TRANSPARENT)
			continue
		var color := "URFDLB".find(text[i])
		if frozen:
			tiles[active * live.size() + i].material_override = paints[color]
		else:
			live[i].set_shader_parameter("detected", PALETTE[color])


func restore() -> void:
	clear_marks()
	if motion:
		motion.kill()
	for tile in tiles:
		tile.material_override = null
	cube.transform = original
