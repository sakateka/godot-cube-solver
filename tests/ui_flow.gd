extends SceneTree

var failures := 0

func _initialize() -> void:
	call_deferred("run_checks")

func check(condition: bool, message: String) -> void:
	if not condition:
		failures += 1
		printerr("FAIL: ", message)

func press_size(button: Button) -> void:
	button.grab_focus()
	for pressed in [true, false]:
		var event := InputEventAction.new()
		event.action = &"ui_accept"
		event.pressed = pressed
		root.push_input(event)

func check_palette(colors) -> void:
	var expected := [Color.WHITE, Color.RED, Color.WEB_GREEN, Color.YELLOW, Color.DARK_ORANGE, Color.BLUE]
	for i in expected.size():
		var button: Button = colors.buttons[i]
		var swatch: ColorRect = button.get_node("ColorRect")
		button.grab_focus()
		var paint: Color = colors.use_color(Color.DIM_GRAY)
		var face := "URFDLB"[i]
		check(swatch.color.is_equal_approx(expected[i]), "palette color for " + face)
		check(paint == expected[i] and colors.color_to_facelet_letter(paint) == face, "paint " + face)
		check(colors.use_color(paint) == Color.DIM_GRAY, "erase " + face)

func run_checks() -> void:
	var scene = load("res://scenes/main.tscn").instantiate()
	root.add_child(scene)
	await process_frame
	var cube = scene.get_node("Cube")
	var colors = scene.get_node("Control/UI/Header/Colors")
	var sizes = scene.get_node("Control/UI/Header/SizeSelector/Buttons")
	var panel = scene.get_node("Control/PanelContainer")
	var solve = scene.get_node("Control/UI/Footer/SolveControls/Solve")
	var next = scene.get_node("Control/UI/Footer/SolveControls/Next")
	var prev = scene.get_node("Control/UI/Footer/SolveControls/Prev")
	check(sizes.get_node("Three").button_pressed, "3x3 selected on startup")
	for size in [3, 4]:
		var selected: Button = sizes.get_node("Three" if size == 3 else "Four")
		var other: Button = sizes.get_node("Four" if size == 3 else "Three")
		press_size(selected)
		check(cube.size == size and selected.button_pressed and not other.button_pressed, "select size %d" % size)
		check(cube.scale.is_equal_approx(Vector3.ONE * (3.0 / size)), "camera framing %d" % size)
		check(colors.color_use_counts == [0, 0, 0, 0, 0, 0], "initial colors %d" % size)
		check_palette(colors)
		cube.fix_colors()
		check(colors.color_use_counts == [size * size, size * size, size * size, size * size, size * size, size * size], "fixed colors %d" % size)
		check(not solve.disabled, "solve enabled %d" % size)
		var solved: String = cube.get_facelet()
		panel._on_rotations_pressed()
		var row = panel.get_node("VBoxContainer/Right")
		var labels := PackedStringArray()
		for button in row.get_children():
			if button.visible:
				labels.append(button.text)
				button.pressed.emit()
		var expected := "R R' R2" if size == 3 else "R R' R2 r r' r2 MR MR' MR2"
		check(" ".join(labels) == expected and solve.moves == labels, "rotation panel %d" % size)
		panel._on_rotations_pressed()
		solve.set_moves([])
		var scramble := "R U F2 L'" if size == 3 else "r U F2 MR' u2"
		for move in scramble.split(" "):
			cube.rotate_layer(move)
			cube._physics_process(3.0)
		var before: String = cube.get_facelet()
		solve.start_solving()
		press_size(other)
		check(cube.size == size and selected.button_pressed, "keep size during solve %d" % size)
		var end = Time.get_ticks_msec() + 10000
		while solve.is_solving and Time.get_ticks_msec() < end:
			await process_frame
		check(not solve.is_solving, "solve completed %d" % size)
		check(solve.moves.size() > 0, "nonempty solution %d" % size)
		press_size(selected)
		check(cube.get_facelet() == before and not solve.moves.is_empty(), "reselect keeps cube and moves %d" % size)
		for i in range(solve.moves.size()):
			next._on_pressed()
			if i == 0:
				press_size(other)
				check(cube.size == size and selected.button_pressed, "keep size during turn %d" % size)
			cube._physics_process(3.0)
		check(cube.get_facelet() == solved, "play solution %d" % size)
		while solve.move_cursor > 0:
			prev._on_pressed()
			cube._physics_process(3.0)
		check(cube.get_facelet() == before, "undo solution %d" % size)
		solve.start_solving()
		cube.clear_colors()
		end = Time.get_ticks_msec() + 5000
		while solve.is_solving and Time.get_ticks_msec() < end:
			await process_frame
		check(not solve.is_solving and solve.moves.is_empty() and solve.disabled, "discard stale result %d" % size)
	press_size(sizes.get_node("Three"))
	check(cube.size == 3 and sizes.get_node("Three").button_pressed, "return to 3x3")
	solve.solve_revision = solve.state_revision
	solve._on_solve_completed({"status": "invalid", "error": "invalid-or-mirrored-corner"})
	var dialogs = solve.find_children("*", "AcceptDialog", false, false)
	check(dialogs.size() == 1 and dialogs[0].dialog_text.contains("corner"), "invalid input shows an explanation")
	print("UI flow checks: ", "PASS" if failures == 0 else "%d failures" % failures)
	scene.queue_free()
	quit(0 if failures == 0 else 1)
