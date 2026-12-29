extends VBoxContainer

const Samples = preload("res://scripts/scan_samples.gd")
const ORDER := [2, 1, 5, 4, 0, 3] # Front, right, back, left, top, bottom in URFDLB.
const NAMES := ["Top", "Right", "Front", "Bottom", "Left", "Back"]
const HINTS := [
	"Align any face with the cube.\nRemember which side is on top.",
	"Turn the whole cube left.\nKeep the same side on top.",
	"Turn left again to show the back.\nKeep the same side on top.",
	"Turn left once more.\nShow the left face.",
	"Return to the first face, then tip the top toward you. Front edge at bottom.",
	"Return to the first face, then tip the bottom toward you. Front edge at top.",
]
const ACCENT := Color("4a408a")
const ScanCube = preload("res://scripts/scan_cube.gd")
const Examples = preload("res://scripts/scan_examples.gd")

@onready var header: Control = $"../Header"
@onready var footer: Control = $"../Footer"
@onready var result_status: Label = $"../Footer/ScanStatus"
@onready var autofix: Button = $"../Footer/ScanActions/Autofix"
@onready var apply: Button = $"../Footer/ScanActions/Apply"
@onready var save: Button = $"../Footer/Controls/Samples/Save"
@onready var scan_button: TextureButton = $"../Footer/Controls/Scan"
@onready var book: TextureButton = $"../Footer/Controls/Rotations"
@onready var collect: Button = $Actions/Examples
@onready var camera := $Camera
@onready var grid: Control = $Grid
@onready var hint: Label = $Hint
@onready var status: Label = $Status
@onready var back: Button = $Actions/Back
@onready var retake: TextureButton = $Actions/Retake
@onready var next: Button = $Actions/Next

var presentation: ScanCube
var examples := Examples.new()
var side: int
var step := 0
var scans: Array[PackedColorArray] = []
var samples := Samples.new()
var frozen := false
var finished := false
var valid := false
var fixed := false
var needs_manual := false
var result := ""
var replacing := false
var previews := ["", "", "", "", "", ""]
var failed := false
var labels := ""
var uncertain := PackedInt32Array()
var previous_back_setting: bool
var previous_picking: bool


func _ready() -> void:
	side = G.cube.size
	presentation = ScanCube.new(G.cube)
	footer.hide()
	header.mouse_behavior_recursive = Control.MOUSE_BEHAVIOR_DISABLED
	header.focus_behavior_recursive = Control.FOCUS_BEHAVIOR_DISABLED
	autofix.pressed.connect(_autofix)
	apply.pressed.connect(_apply)
	save.pressed.connect(_examples)
	footer.get_node("Controls/Reset").pressed.connect(_stop_return)
	footer.get_node("Controls/Fix").pressed.connect(queue_free)
	footer.get_node("Controls/Clear").pressed.connect(queue_free)
	collect.pressed.connect(_examples)
	scans.resize(6)
	previous_picking = get_viewport().physics_object_picking
	get_viewport().physics_object_picking = false
	previous_back_setting = get_tree().quit_on_go_back
	get_tree().quit_on_go_back = false
	camera.frame_ready.connect(_frame)
	camera.failed.connect(_failed)
	$Actions/Cancel.pressed.connect(queue_free)
	back.pressed.connect(_back)
	retake.pressed.connect(retake_face)
	next.pressed.connect(_next)
	grid.draw.connect(_draw_grid)
	_begin(0)


func open() -> void:
	camera.start()


func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_GO_BACK_REQUEST:
		queue_free()


func _exit_tree() -> void:
	if is_instance_valid(footer):
		footer.show()
		header.mouse_behavior_recursive = Control.MOUSE_BEHAVIOR_INHERITED
		header.focus_behavior_recursive = Control.FOCUS_BEHAVIOR_INHERITED
		_result_controls(false)
		for i in 6:
			G.color_manager.update_color_ui_for(i)
	get_viewport().physics_object_picking = previous_picking
	get_tree().quit_on_go_back = previous_back_setting
	if presentation != null and is_instance_valid(G.cube):
		presentation.restore()


func _begin(index: int) -> void:
	step = index
	failed = false
	collect.disabled = false
	camera.sampling = true
	frozen = false
	finished = false
	samples.clear()
	labels = ""
	collect.visible = step == 0 and not replacing
	collect.text = "Samples on" if examples.enabled else "Samples off"
	examples.current = null
	hint.text = HINTS[step]
	if replacing and step < 4:
		hint.text = "Show the %s face again. Keep the original side on top." % NAMES[ORDER[step]].to_lower()
	if not replacing:
		for i in range(step, 6):
			previews[ORDER[i]] = ""
			presentation.clear_face(ORDER[i])
	presentation.turn_to(ORDER[step], camera.get_texture())
	_update_counts()
	back.visible = not collect.visible
	back.text = "Back"
	back.disabled = step == 0 and not replacing
	retake.visible = false
	retake.disabled = false
	next.text = "Capture"
	next.disabled = true
	status.text = "Align the stickers with the cube." if camera.is_processing() else "Waiting for camera…"
	grid.queue_redraw()


func _failed(message: String) -> void:
	if finished or frozen:
		return
	failed = true
	collect.disabled = true
	status.text = message
	next.text = "Retry"
	next.disabled = false


func _frame(image: Image) -> void:
	if frozen or finished or failed or presentation.motion.is_running():
		return
	if examples.enabled:
		examples.current = image
	var colors := Samples.sample(image, side)
	var stable := samples.update(colors)
	next.disabled = samples.frames == 0
	if next.disabled:
		labels = ""
		status.text = "More light needed. Keep fingers outside the grid."
	else:
		labels = CubeSolver.scan_colors(samples.average).facelets
		var same := step > 0 and Samples.similar(scans[ORDER[step - 1]], samples.average, 0.15)
		status.text = "Show the next face or tap Capture." if same else "Hold still for auto capture"
		if stable and not same:
			_freeze()
			return
	presentation.show_labels(labels, false)


func _freeze() -> void:
	camera.sampling = false
	frozen = true
	presentation.show_labels(labels, true)
	if step == 5 or replacing:
		_accept()
		return
	retake.visible = true
	next.text = "Next"
	status.text = "Captured. Tap the camera to retake."
	_update_counts()
	grid.queue_redraw()


func _back() -> void:
	if replacing:
		camera.stop()
		examples.current = null
		_finish(true)
	elif step > 0:
		_begin(step - 1)
		if not camera.is_processing():
			open()


func retake_face() -> void:
	if finished:
		replacing = true
		step = ORDER.find(presentation.nearest_face())
		presentation.clear_marks()
		presentation.show_result(examples.recognized, false)
		footer.hide()
		show()
	_begin(step)
	if not camera.is_processing():
		open()


func _next() -> void:
	if finished or next.disabled:
		return
	if failed:
		_begin(step)
		open()
	elif not frozen:
		_freeze()
	else:
		_accept()


func _accept() -> void:
	var face: int = ORDER[step]
	previews[face] = labels
	examples.accept(face)
	scans[face] = samples.average.duplicate()
	if step == 5 or replacing:
		camera.stop()
		_finish(false)
	else:
		_begin(step + 1)
		if not camera.is_processing():
			open()


func _all_samples() -> PackedColorArray:
	var all := PackedColorArray()
	for face in scans:
		all.append_array(face)
	return all


func _finish(cancel_retake: bool) -> void:
	finished = true
	replacing = false
	hide()
	_result_controls(true)
	footer.show()
	if not cancel_retake:
		examples.recognized = "".join(previews)
		_original_result()
	_show_result(true)


func _result_controls(enabled: bool) -> void:
	footer.get_node("Rotations").visible = not enabled
	footer.get_node("SolveControls").visible = not enabled
	book.disabled = enabled
	book.self_modulate.a = 0.35 if enabled else 1.0
	scan_button.tooltip_text = "Retake the face in front" if enabled else "Scan cube"
	footer.get_node("ScanActions").visible = enabled
	result_status.visible = enabled
	save.visible = enabled and examples.enabled


func _original_result() -> void:
	result = examples.recognized
	examples.rotations.fill(0)
	var orientation := CubeSolver.scan_orientation(result)
	valid = orientation.status == "ok" and orientation.turns.count(0) == 6
	fixed = false
	needs_manual = false
	uncertain.clear()
	if valid:
		return
	if orientation.status == "ok":
		for face in 6:
			if orientation.turns[face] != 0:
				for i in side * side:
					uncertain.append(face * side * side + i)
		return
	# Compare the six measured groups without changing any preview labels.
	var estimate := CubeSolver.scan_colors(_all_samples())
	if not estimate.is_empty():
		uncertain = estimate.uncertain
		for i in result.length():
			if result[i] != estimate.facelets[i] and i not in uncertain:
				uncertain.append(i)


func _autofix() -> void:
	if not finished or autofix.disabled:
		return
	if fixed:
		_original_result()
	else:
		var correction := CubeSolver.scan_autofix(_all_samples(), result)
		if correction.is_empty():
			needs_manual = true
		else:
			result = correction.facelets
			examples.rotations = correction.turns
			for i in 6:
				for turn in examples.rotations[i]:
					_rotate(i)
			valid = true
			fixed = true
	_show_result(false)


func _rotate(face: int) -> void:
	var start := face * side * side
	var old := result
	for i in side * side:
		var src := start + (side - 1 - i % side) * side + i / side
		result[start + i] = old[src]


func _button_color(button: Button, color: Color) -> void:
	var style: StyleBoxFlat = next.get_theme_stylebox("normal").duplicate()
	style.bg_color = color
	for state in ["normal", "hover", "pressed"]:
		button.add_theme_stylebox_override(state, style)
	button.add_theme_color_override("font_disabled_color", Color("515968"))
	button.add_theme_stylebox_override("disabled", next.get_theme_stylebox("disabled"))


func _show_result(align: bool) -> void:
	presentation.show_result(result, align)
	_update_counts()
	autofix.text = "Undo" if fixed else "Autofix"
	autofix.disabled = needs_manual or (valid and not fixed)
	var normal := Color("53479499")
	_button_color(apply, Color("32b979c9") if valid else normal)
	_button_color(autofix, Color("ffc44f") if not valid else normal)
	var marks := uncertain
	var color := Color("095334")
	var background := Color("d5f3df")
	if fixed:
		marks = PackedInt32Array()
		for i in result.length():
			if result[i] != examples.recognized[i]:
				marks.append(i)
		result_status.text = "Fixed 1 sticker" if marks.size() == 1 else "Fixed %d stickers" % marks.size()
	elif valid:
		result_status.text = "Cube is valid"
	elif needs_manual:
		color = Color("952431")
		background = Color("ffe0df")
		result_status.text = "Manual correction needed"
	else:
		color = Color("754100")
		background = Color("ffedbb")
		result_status.text = "Check sticker colors"
	var style := StyleBoxFlat.new()
	style.set_corner_radius_all(10)
	style.bg_color = background
	result_status.add_theme_stylebox_override("normal", style)
	result_status.add_theme_color_override("font_color", color)
	presentation.mark(marks, fixed)


func _stop_return() -> void:
	if finished and presentation != null and presentation.motion.is_running():
		presentation.motion.kill()


func _input(event: InputEvent) -> void:
	if event is InputEventScreenDrag:
		_stop_return()


func _apply() -> void:
	if not finished or G.cube.size != side:
		return
	var pose: Basis = G.cube.basis
	if presentation.motion.is_running():
		pose = Basis.IDENTITY.scaled(G.cube.scale)
	if not G.cube.set_facelet(result, true):
		return
	presentation.restore()
	presentation = null
	G.cube.basis = pose
	queue_free()


func _update_counts() -> void:
	var visible_colors := result if finished else ""
	if not finished:
		for face in 6:
			if face != ORDER[step]:
				visible_colors += previews[face]
			elif frozen:
				visible_colors += labels
	for i in 6:
		G.color_manager.labels[i].text = str(visible_colors.count("URFDLB"[i]))


func _draw_grid() -> void:
	var slot := grid.size.x / 6
	var width := minf(slot - 26, grid.size.y - 52)
	var cell := width / side
	for i in 6:
		var face: int = ORDER[i]
		var center := Vector2(slot * (i + 0.5), (grid.size.y - 42) / 2)
		var rect := Rect2(center - Vector2.ONE * width / 2, Vector2.ONE * width)
		var text: String = previews[face]
		if i == step and frozen:
			text = labels
		grid.draw_rect(rect.grow(5), ACCENT if i == step else Color("50617c"))
		for j in side * side:
			var tile := Rect2(rect.position + Vector2(j % side, j / side) * cell, Vector2.ONE * cell)
			var color: Color = Color("ccd6e6") if text.is_empty() else ScanCube.PALETTE["URFDLB".find(text[j])]
			grid.draw_rect(tile.grow(-1), color)
		if i == step:
			grid.draw_rect(rect.grow(9), Color.WHITE, false, 5)
		grid.draw_string(get_theme_default_font(), Vector2(i * slot, grid.size.y - 2),
				NAMES[face], HORIZONTAL_ALIGNMENT_CENTER, slot, 33, ACCENT if i == step else Color("192438"))


func _examples() -> void:
	if not finished:
		examples.toggle()
		_begin(0)
		if examples.enabled:
			hint.text = "Fit the first face. You can save the six photos and labels after scanning."
		if not camera.is_processing() and not camera.waiting:
			open()
		return
	var filename := "cube-%dx%d-%s.zip" % [side, side, Time.get_datetime_string_from_system().replace(":", "-")]
	if DisplayServer.has_feature(DisplayServer.FEATURE_NATIVE_DIALOG_FILE):
		var error := DisplayServer.file_dialog_show("Save samples", "", filename, false,
				DisplayServer.FILE_DIALOG_MODE_SAVE_FILE, ["*.zip"], _save_selected)
		if error == OK:
			return
	var folder := OS.get_system_dir(OS.SYSTEM_DIR_DOWNLOADS)
	if folder.is_empty() or not DirAccess.dir_exists_absolute(folder):
		folder = OS.get_user_data_dir()
	var path := folder.path_join(filename)
	if FileAccess.file_exists(path):
		result_status.text = "File already exists. Try again in a second."
		return
	_save_selected(true, [path], 0)


func _save_selected(ok: bool, paths: PackedStringArray, _filter: int) -> void:
	if not ok or paths.is_empty():
		return
	var error := examples.save(paths[0], scans, result, valid)
	if error != OK:
		result_status.text = "Could not save samples. " + error_string(error)
	elif paths[0].begins_with("content://"):
		result_status.text = "Samples saved."
	else:
		result_status.text = "Saved in " + paths[0].get_base_dir()
