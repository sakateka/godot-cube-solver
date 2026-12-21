extends SceneTree

var failures: int = 0

func _initialize() -> void:
	call_deferred("run_checks")

func check(condition: bool, message: String) -> void:
	if not condition:
		failures += 1
		printerr("FAIL: ", message)

func run_checks() -> void:
	var scene = load("res://scenes/main.tscn").instantiate()
	root.add_child(scene)
	await process_frame
	var cube = scene.get_node("Cube")
	for token in ["", "R22", "Mr", "2Rw", "M", "x", "rw", "Ri"]:
		check(CubeSolver.parse_turn(token, 4).is_empty(), "invalid move " + token)
	for token in ["r", "MR", "Rw", "2R"]:
		check(CubeSolver.parse_turn(token, 3).is_empty(), "unsupported on 3x3 " + token)
	for size in [3, 4]:
		cube.set_size(size)
		cube.fix_colors()
		var solved := ""
		for face in "URFDLB":
			solved += face.repeat(size * size)
		check(cube.get_facelet() == solved, "solved layout %d" % size)
		for face in "URFDLB":
			var aliases := {face: face}
			if size == 4:
				aliases[face.to_lower()] = face + "w"
				aliases["M" + face] = "2" + face
			for base in aliases:
				for suffix in ["", "'", "2"]:
					var move: String = base + suffix
					cube.rotate_layer(move)
					cube._physics_process(3.0)
					var actual: String = cube.get_facelet()
					check(actual != solved, "move " + move)
					var inverse: String = aliases[base] + {"": "'", "'": "", "2": "2"}[suffix]
					cube.rotate_layer(inverse)
					cube._physics_process(3.0)
					check(cube.get_facelet() == solved, "inverse " + inverse)
					var result := CubeSolver.solve(actual, size)
					check(result.status == "ok", "solve " + move)
					cube.rotate_layer(move)
					cube._physics_process(3.0)
					for turn in result.get("moves", []):
						cube.rotate_layer(turn)
						cube._physics_process(3.0)
					check(cube.get_facelet() == solved, "play " + move)
					cube.fix_colors()
		cube.clear_colors()
		check(cube.get_facelet() == ".".repeat(6 * size * size), "clear %s" % size)
	print("Cube size checks: ", "PASS" if failures == 0 else "%d failures" % failures)
	scene.queue_free()
	quit(0 if failures == 0 else 1)
