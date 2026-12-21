class_name SolveButton
extends Button

@onready var left: Label = $"../../Rotations/Panel/Text/Left"
@onready var right: Label = $"../../Rotations/Panel/Text/Right"

var solver := CubeSolver.new()
var is_solving := false
var animation_tween: Tween
var moves := PackedStringArray()
var move_cursor := 0
var state_revision := 0
var solve_revision := 0


func _ready() -> void:
	set_process(false)


func set_moves(new_moves: PackedStringArray) -> void:
	moves = new_moves
	move_cursor = 0
	update_move_labels()


func update_move_labels() -> void:
	left.text = " ".join(moves.slice(0, move_cursor))
	right.text = " ".join(moves.slice(move_cursor))


func _on_face_color_changed() -> void:
	state_revision += 1
	set_moves([])
	if is_solving:
		solver.cancel()
	else:
		modulate = Color.WHITE
		disabled = G.color_manager.colors_available()


func _on_pressed() -> void:
	if is_solving:
		solver.cancel()
	else:
		start_solving()


func start_solving() -> void:
	if is_solving or G.cube.is_rotating():
		return
	solve_revision = state_revision
	if not solver.start(G.cube.get_facelet(), G.cube.size):
		_on_solve_completed({"status": "error", "error": "Could not start solver."})
		return
	is_solving = true
	text = "Stop"
	animation_tween = create_tween().set_loops()
	for color in [Color.LIGHT_GREEN, Color.LIGHT_CORAL, Color.LIGHT_BLUE, Color.WHITE]:
		animation_tween.tween_property(self, "modulate", color, 0.5)
	set_process(true)


func _process(_delta: float) -> void:
	var result := solver.poll()
	if not result.is_empty():
		_on_solve_completed(result)


func _on_solve_completed(result: Dictionary) -> void:
	set_process(false)
	is_solving = false
	text = "Solve"
	if animation_tween:
		animation_tween.kill()
		animation_tween = null
	modulate = Color.WHITE
	disabled = G.color_manager.colors_available()
	if solve_revision != state_revision or result.status == "cancelled":
		return
	if result.status == "ok":
		set_moves(result.moves)
		return

	set_moves([])
	modulate = Color.RED
	var dialog := AcceptDialog.new()
	dialog.title = "Cannot solve"
	dialog.dialog_text = _error_message(result.error)
	dialog.confirmed.connect(dialog.queue_free)
	dialog.close_requested.connect(dialog.queue_free)
	add_child(dialog)
	dialog.popup_centered()


func _error_message(reason: String) -> String:
	match reason:
		"invalid-length", "unknown-colour", "colour-count":
			return "Fill every sticker and use the correct number of each color."
		"centre-count":
			return "Check the number of center stickers for each color."
		"invalid-corner", "invalid-or-mirrored-corner", "duplicate-corner":
			return "Invalid corner colors. Check that every corner is entered correctly."
		"twisted-corner":
			return "A corner is twisted. Check the orientation of the corner colors."
		"invalid-wing", "duplicate-wing":
			return "Invalid edge colors. Check both stickers on each edge piece."
		"flipped-edge":
			return "An edge is flipped. Check the orientation of the edge colors."
		"permutation-parity":
			return "Two pieces are swapped. Check the positions of the edges and corners."
	return reason


func _exit_tree() -> void:
	solver.cancel()
