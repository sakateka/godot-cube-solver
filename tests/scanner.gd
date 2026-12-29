extends SceneTree

const Samples = preload("res://scripts/scan_samples.gd")
const COLORS := [Color.WHITE, Color.RED, Color.WEB_GREEN, Color.YELLOW, Color.DARK_ORANGE, Color.BLUE]
var failures := 0


func _initialize() -> void:
	call_deferred("run_checks")


func check(condition: bool, message: String) -> void:
	if not condition:
		failures += 1
		printerr("FAIL: ", message)


func frame(text: String, side: int) -> Image:
	var image := Image.create(480, 480, false, Image.FORMAT_RGB8)
	image.fill(Color.BLACK)
	var width := 400 / side
	for i in text.length():
		var origin := Vector2i(40 + (i % side) * width, 40 + (i / side) * width)
		var tile := Rect2i(origin, Vector2i.ONE * width)
		image.fill_rect(tile.grow(-6), COLORS["URFDLB".find(text[i])])
		image.fill_rect(Rect2i(tile.get_center(), Vector2i(9, 9)), Color.WHITE)
	return image


func check_zip(scanner, input: String, side: int) -> void:
	var target := FileAccess.create_temp(FileAccess.WRITE, "scan-test", "zip")
	var path := target.get_path_absolute()
	target.close()
	var err: Error = scanner.examples.save(path, scanner.scans, scanner.result, scanner.valid)
	check(err == OK, "save ZIP " + error_string(err))
	var zip := ZIPReader.new()
	if zip.open(path) != OK:
		check(false, "open sample archive")
		return
	var metadata = JSON.parse_string(zip.read_file("scan.json").get_string_from_utf8())
	check(metadata.reviewed == input and metadata.valid, "reviewed facelets")
	if side == 4:
		check(metadata.clockwise_quarter_turns[5] == 3 and metadata.recognized != input, "saved rotation")
	check(metadata.samples_srgb.size() == input.length(), "exported samples")
	check(metadata.size == side and zip.get_files().size() == 7, "archive size")
	for face in "URFDLB":
		var image := Image.new()
		check(image.load_png_from_buffer(zip.read_file(face + ".png")) == OK, "PNG " + face)
		check(image.get_size() == Vector2i(404, 404), "camera crop " + face)
	zip.close()


func run_checks() -> void:
	var scene = load("res://scenes/main.tscn").instantiate()
	root.add_child(scene)
	await process_frame
	var cube = scene.get_node("Cube")
	var solve = scene.get_node("Control/UI/Footer/SolveControls/Solve")
	var button: TextureButton = scene.get_node("Control/UI/Footer/Controls/Scan")
	var book: TextureButton = scene.get_node("Control/UI/Footer/Controls/Rotations")
	check(button.get_index() == book.get_index() + 1, "camera follows book")
	check(button.texture_normal != null and button.texture_pressed != null, "camera icons")
	check(not solve.get_parent().has_node("Scan"), "no duplicate scan button")
	var camera_rect := button.get_global_rect()
	var colors = scene.get_node("Control/UI/Header/Colors")
	for side in [3, 4]:
		cube.set_size(side)
		cube.fix_colors()
		var moves := "R U F2 L' B D2 R2" if side == 3 else "r U F2 MR' u2 B f D2"
		for move in moves.split(" "):
			cube.rotate_layer(move)
			cube._physics_process(3.0)
		var input: String = cube.get_facelet()
		cube.rotate_y(0.6)
		var pose: Transform3D = cube.transform
		solve.set_moves(["U"])
		button.pressed.emit()
		var scanner = scene.get_node("Control/UI/Scanner")
		check(colors.is_visible_in_tree() and cube.is_visible_in_tree(), "main interface stays visible")
		scanner.presentation.motion.custom_step(3.0)
		check(cube.position == pose.origin and cube.scale.is_equal_approx(pose.basis.get_scale()), "keep cube framing")
		check(cube.quaternion.is_equal_approx(Quaternion.IDENTITY), "align like Reset")
		scanner.camera.stop()
		scanner._failed("No camera")
		check(scanner.next.text == "Retry", "retry after camera failure")
		scanner.queue_free()
		await process_frame
		check(cube.get_facelet() == input and cube.transform.is_equal_approx(pose), "cancel restores cube")
		check(solve.moves.size() == 1 and button.is_visible_in_tree(), "cancel preserves moves")
		check(not cube.set_facelet("X") and cube.get_facelet() == input, "reject malformed input")
		scanner = load("res://scenes/scanner.tscn").instantiate()
		scene.get_node("Control/UI").add_child(scanner)
		scanner.examples.enabled = true
		for i in 6:
			var face: int = [2, 1, 5, 4, 0, 3][i]
			var text := input.substr(face * side * side, side * side)
			var image := frame(text, side)
			if side == 4 and i == 2:
				image.rotate_90(CLOCKWISE)
			scanner.presentation.motion.custom_step(3.0)
			check(cube.position == pose.origin and cube.scale.is_equal_approx(pose.basis.get_scale()), "no zoom during scan")
			if i == 0:
				scanner._frame(frame("U".repeat(side * side), side))
				scanner._frame(image)
				check(scanner.samples.frames == 1, "movement resets stability")
				scanner._next()
				check(scanner.frozen, "manual capture")
				check(scanner.retake.texture_normal == button.texture_normal, "camera icon during capture")
				scanner.retake.pressed.emit()
				check(not scanner.frozen and scanner.step == 0, "retake current capture")
				scanner.presentation.motion.custom_step(3.0)
			for k in Samples.REQUIRED:
				scanner._frame(image)
			check(scanner.frozen, "auto capture face %d" % i)
			if i < 5:
				scanner._next()
		check(scanner.finished and not scanner.camera.is_processing(), "finish on sixth capture")
		check(scanner.apply.is_visible_in_tree() and not scanner.grid.is_visible_in_tree(), "replace thumbnails")
		await process_frame
		check(book.is_visible_in_tree() and book.disabled, "keep book in place while inspecting")
		check(button.is_visible_in_tree() and button.get_global_rect() == camera_rect, "same camera position with Save ZIP")
		check(cube.visible and colors.is_visible_in_tree(), "main interface")
		scanner.presentation.motion.custom_step(3.0)
		check(cube.quaternion.is_equal_approx(Quaternion.IDENTITY), "return front")
		var drag := InputEventScreenDrag.new()
		drag.relative = Vector2(-PI / 2 / scene.ROTATION_SPEED, 0)
		drag.position = root.get_visible_rect().get_center()
		root.push_input(drag, true)
		check(scanner.presentation.nearest_face() == 1, "free inspection")
		if side == 4:
			var raw: String = scanner.result
			check(raw != input and not scanner.valid and not scanner.autofix.disabled, "preserve raw orientation")
			scanner.autofix.pressed.emit()
			check(scanner.valid and scanner.result == input and scanner.autofix.text == "Undo", "correct orientation")
			check(scanner.presentation.pulse.is_running(), "flash corrections")
			scanner.autofix.pressed.emit()
			check(scanner.result == raw and not scanner.valid, "undo")
			scanner.autofix.pressed.emit()
		else:
			check(scanner.autofix.disabled and scanner.valid, "disable autofix on valid cube")
		check(scanner.result == input and scanner.presentation.nearest_face() == 1, "preserve inspection pose")
		button.pressed.emit()
		check(scanner.ORDER[scanner.step] == 1, "retake nearest")
		scanner._back()
		check(scanner.result == input and scanner.finished and scanner.valid, "cancel retake")
		check_zip(scanner, input, side)
		scanner.apply.pressed.emit()
		await process_frame
		check(cube.get_facelet() == input, "import %d" % side)
		check(not book.disabled and button.is_visible_in_tree() and solve.is_visible_in_tree(), "restore toolbar")
		check(solve.moves.is_empty() and not solve.disabled and not colors.colors_available(), "palette updated")
		var result := CubeSolver.solve(input, side)
		for move in result.moves:
			cube.rotate_layer(move)
			cube._physics_process(3.0)
		var final: String = cube.get_facelet()
		for start in range(0, final.length(), side * side):
			check(final.substr(start, side * side) == final[start].repeat(side * side), "scan to solution %d" % side)
	cube.set_size(3)
	var scanner = load("res://scenes/scanner.tscn").instantiate()
	scene.get_node("Control/UI").add_child(scanner)
	for i in 6:
		scanner.presentation.motion.custom_step(3.0)
		scanner._frame(frame("U".repeat(9), 3))
		scanner._next()
		if i < 5:
			scanner._next()
	check(scanner.finished and not scanner.valid, "manual capture completes last face")
	scanner.autofix.pressed.emit()
	check(scanner.needs_manual and scanner.autofix.disabled, "reject indistinguishable colors")
	check(scanner.result == "U".repeat(54) and not scanner.apply.disabled, "keep failed scan")
	scanner.apply.pressed.emit()
	await process_frame
	check(cube.get_facelet() == "U".repeat(54) and solve.disabled, "apply unbalanced colors")
	check(colors.color_use_counts == [54, 0, 0, 0, 0, 0] and colors.buttons[0].disabled, "excess counts")
	colors.on_color_pressed(5)
	check(colors.use_color(colors.colors[0]) == colors.colors[5] and colors.color_use_counts[0] == 53, "manual repair")
	scanner = load("res://scenes/scanner.tscn").instantiate()
	scene.get_node("Control/UI").add_child(scanner)
	for i in 6:
		var face: int = scanner.ORDER[i]
		var image := frame("URFDLB"[face].repeat(9), 3)
		if face == 5:
			image.fill_rect(Rect2i(50, 50, 110, 110), Color(0.64, 0.72, 0.85))
		scanner.presentation.motion.custom_step(3.0)
		scanner._frame(image)
		scanner._next()
		if i < 5:
			scanner._next()
	check(not scanner.valid and scanner.result[45] == "U" and 45 in scanner.uncertain, "mark washed-out blue")
	scanner.autofix.pressed.emit()
	check(scanner.valid and scanner.result[45] == "B" and scanner.result_status.text == "Fixed 1 sticker", "correct blue")
	scanner.presentation.pulse.custom_step(2.0)
	cube.rotation = Vector3(-PI/2, 0, 0)
	button.pressed.emit()
	check(scanner.step == 5, "retake last face")
	scanner.presentation.motion.custom_step(3.0)
	scanner._frame(frame("D".repeat(9), 3))
	scanner._next()
	check(scanner.finished and not scanner.fixed and not scanner.valid, "revalidate after retake")
	scanner.footer.get_node("Controls/Clear").pressed.emit()
	await process_frame
	check(button.is_visible_in_tree() and cube.get_facelet() == ".".repeat(54), "clear exits scanner")
	print("Scanner checks: ", "PASS" if failures == 0 else "%d failures" % failures)
	quit(0 if failures == 0 else 1)
