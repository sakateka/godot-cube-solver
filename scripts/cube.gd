class_name Cube
extends Node3D

const PI_2 = PI / 2
const POSITION_META = "origin_position"
const ROTATION_SPEED = 2
const CUBIE_SPACING = 1.1

var size: int = 3
var layer: Node3D
var rotation_axis: Vector3
var target_rotation: Vector3
var rotation_sign: float = 1.0
var target_angle: float = 0.0
var current_angle: float = 0.0
var in_rotation: bool = false
var facelet_before_rotation: String

var faceScene: PackedScene = preload("res://scenes/face.tscn")
var cubieScene: PackedScene = preload("res://scenes/cubie.tscn")
var cubies: Array[MeshInstance3D] = []

func _ready() -> void:
	G.cube = self
	_create_cubies()

func set_size(new_size: int) -> void:
	if new_size != 3 and new_size != 4:
		push_error("Cube size must be 3 or 4")
		return
	size = new_size
	# Keep both sizes within the same camera framing and touch area.
	scale = Vector3.ONE * (3.0 / size)
	if not is_node_ready():
		return
	# Freeing the pivot also frees any cubies currently being animated.
	if is_instance_valid(layer):
		layer.free()
		layer = null
	in_rotation = false
	for cubie in cubies:
		if is_instance_valid(cubie):
			cubie.free()
	cubies.clear()
	_create_cubies()
	G.color_manager.mark_all_colors_as_unused()

func _create_cubies() -> void:
	var edge := (size - 1) * 0.5
	for x in range(size):
		for y in range(size):
			for z in range(size):
				if x != 0 and x != size - 1 and y != 0 and y != size - 1 and z != 0 and z != size - 1:
					continue
				var pos := Vector3(x - edge, y - edge, z - edge) * CUBIE_SPACING
				var cubie: MeshInstance3D = cubieScene.instantiate()
				cubie.position = pos
				cubie.set_meta(POSITION_META, pos)
				spawn_faces(cubie)
				add_child(cubie)
				cubies.append(cubie)

# Positions are in cube-local units; directions are outward face normals.
static func position_to_index_in_group(direction: Vector3, cubie_pos: Vector3, cube_size: int = 3) -> int:
	var grid_x: float
	var grid_y: float
	match Vector3(round(direction.x), round(direction.y), round(direction.z)):
		Vector3.UP:
			grid_x = cubie_pos.x
			grid_y = -cubie_pos.z
		Vector3.DOWN:
			grid_x = cubie_pos.x
			grid_y = cubie_pos.z
		Vector3.LEFT:
			grid_x = cubie_pos.z
			grid_y = cubie_pos.y
		Vector3.RIGHT:
			grid_x = -cubie_pos.z
			grid_y = cubie_pos.y
		Vector3.MODEL_FRONT:
			grid_x = cubie_pos.x
			grid_y = cubie_pos.y
		Vector3.MODEL_REAR:
			grid_x = -cubie_pos.x
			grid_y = cubie_pos.y
		_:
			push_error("Invalid face direction: ", direction)
			return -1
	var edge := (cube_size - 1) * 0.5
	var column := roundi(grid_x / CUBIE_SPACING + edge)
	var row := roundi(-grid_y / CUBIE_SPACING + edge)
	return row * cube_size + column

func spawn_faces(cubie: MeshInstance3D) -> void:
	var pos := cubie.position
	var edge := (size - 1) * 0.5 * CUBIE_SPACING
	if is_equal_approx(absf(pos.x), edge):
		spawn_face(cubie, Vector3(signf(pos.x), 0, 0))
	if is_equal_approx(absf(pos.y), edge):
		spawn_face(cubie, Vector3(0, signf(pos.y), 0))
	if is_equal_approx(absf(pos.z), edge):
		spawn_face(cubie, Vector3(0, 0, signf(pos.z)))

func spawn_face(cubie: MeshInstance3D, direction: Vector3) -> void:
	var face: Face = faceScene.instantiate()
	face.for_direction(direction * CUBIE_SPACING)
	cubie.add_child(face)

func get_facelet() -> String:
	if in_rotation:
		return facelet_before_rotation
	var facelet_str: Array[String]
	facelet_str.resize(6 * size * size)
	facelet_str.fill(".")
	for cubie in cubies:
		var cubie_transform := cubie.transform
		for face in cubie.get_children():
			if face is Face:
				var real_face_pos: Vector3 = cubie_transform.basis * face.position
				var index := Face.position_to_index(cubie_transform.origin, real_face_pos, size)
				facelet_str[index] = G.color_manager.color_to_facelet_letter(face.get_color())
	return "".join(facelet_str)

func set_facelet(text: String, allow_unbalanced := false) -> bool:
	if in_rotation or text.length() != 6 * size * size:
		return false
	var counts: Array[int] = [0, 0, 0, 0, 0, 0]
	for letter in text:
		var color := "URFDLB".find(letter)
		if color < 0:
			return false
		counts[color] += 1
		if not allow_unbalanced and counts[color] > size * size:
			return false
	reset_cubie_rotations()
	rotation = Vector3.ZERO
	for cubie in cubies:
		for face in cubie.get_children():
			if face is Face:
				var index := Face.position_to_index(cubie.position, face.position, size)
				face.set_color(G.color_manager.colors["URFDLB".find(text[index])])
	G.color_manager.color_use_counts = counts
	for i in 6:
		G.color_manager.update_color_ui_for(i)
	G.color_manager.face_color_changed.emit()
	return true

func is_rotating() -> bool:
	return in_rotation

func _physics_process(delta: float) -> void:
	if not in_rotation:
		return
	var angle := minf(delta * ROTATION_SPEED, target_angle - current_angle)
	current_angle += angle
	layer.rotate_object_local(rotation_axis, angle * rotation_sign)
	if current_angle >= target_angle:
		layer.rotation = target_rotation
		for cubie in layer.get_children():
			cubie.reparent(self)
			_snap_cubie(cubie)
		layer.free()
		layer = null
		in_rotation = false

func _snap_cubie(cubie: Node3D) -> void:
	var edge := (size - 1) * 0.5
	var pos := cubie.position / CUBIE_SPACING
	cubie.position = Vector3(round(pos.x + edge) - edge, round(pos.y + edge) - edge, round(pos.z + edge) - edge) * CUBIE_SPACING
	var b := cubie.basis
	cubie.basis = Basis(b.x.round(), b.y.round(), b.z.round())

# R turns the outer layer, r both layers and MR the inner layer.
func rotate_layer(move: String) -> void:
	if move.is_empty() or in_rotation:
		return
	var turn := CubeSolver.parse_turn(move, size)
	if turn.is_empty():
		push_error("Unsupported rotation: ", move)
		return
	facelet_before_rotation = get_facelet()
	rotation_axis = Face.face_directions[turn.face]
	rotation_sign = 1.0 if turn.power == 3 else -1.0
	target_angle = PI if turn.power == 2 else PI_2
	current_angle = 0.0
	layer = Node3D.new()
	$CubieRoot.add_child(layer)
	var edge := (size - 1) * 0.5 * CUBIE_SPACING
	for cubie in cubies:
		var depth := roundi((edge - cubie.position.dot(rotation_axis)) / CUBIE_SPACING)
		if turn.first_layer <= depth and depth <= turn.last_layer:
			cubie.reparent(layer)
	target_rotation = calculate_target_rotation()
	in_rotation = true

func calculate_target_rotation() -> Vector3:
	layer.rotate_object_local(rotation_axis, target_angle * rotation_sign)
	var target := layer.rotation
	layer.rotation = Vector3.ZERO
	return target

func clear_colors() -> void:
	for cubie in cubies:
		for face in cubie.get_children():
			if face is Face:
				face.clear_color()
	G.color_manager.mark_all_colors_as_unused()

func fix_colors() -> void:
	reset_cubie_rotations()
	for cubie in cubies:
		for face in cubie.get_children():
			if face is Face:
				face.reset_color()
	G.color_manager.mark_all_colors_as_used()

func reset_cubie_rotations() -> void:
	if in_rotation:
		for cubie in layer.get_children():
			cubie.reparent(self)
		layer.free()
		layer = null
		in_rotation = false
	for cubie in cubies:
		for face in cubie.get_children():
			if face is Face:
				face.rotation = Vector3.ZERO
		cubie.rotation = Vector3.ZERO
		cubie.position = cubie.get_meta(POSITION_META) as Vector3
