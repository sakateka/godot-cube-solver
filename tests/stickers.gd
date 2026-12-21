extends RefCounted

# Record how the animated cube moves each sticker. Reuse these permutations
# to replay long solutions without advancing the scene for every turn.
var solved: String
var permutations: Dictionary[String, PackedInt32Array] = {}


func _init(cube: Cube, size: int) -> void:
	cube.set_size(size)
	cube.fix_colors()
	solved = cube.get_facelet()
	for face in "URFDLB":
		var bases := [face]
		if size == 4:
			bases.append_array([face.to_lower(), "M" + face])
		for base in bases:
			for suffix in ["", "2", "'"]:
				var move: String = base + suffix
				var before := _positions(cube)
				cube.rotate_layer(move)
				cube._physics_process(3.0)
				var after := _positions(cube)
				var sources := PackedInt32Array()
				sources.resize(solved.length())
				for sticker in after:
					sources[after[sticker]] = before[sticker]
				permutations[move] = sources
	cube.fix_colors()


func _positions(cube: Cube) -> Dictionary[Node, int]:
	var positions: Dictionary[Node, int] = {}
	for cubie in cube.cubies:
		for face in cubie.get_children():
			if face is Face:
				positions[face] = Face.position_to_index(cubie.position, cubie.basis * face.position, cube.size)
	return positions


func replay(input: String, moves: PackedStringArray) -> String:
	var stickers := input.to_ascii_buffer()
	for move in moves:
		if not permutations.has(move):
			return ""
		var before := stickers.duplicate()
		var sources := permutations[move]
		for i in sources.size():
			stickers[i] = before[sources[i]]
	return stickers.get_string_from_ascii()


func is_solved(input: String) -> bool:
	if input.length() != solved.length():
		return false
	var area := solved.length() / 6
	for i in range(0, solved.length(), area):
		if input.substr(i, area) != input[i].repeat(area):
			return false
	return true
