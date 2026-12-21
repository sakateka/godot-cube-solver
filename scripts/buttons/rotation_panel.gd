extends PanelContainer

@onready var right: Label = $"../UI/Footer/Rotations/Panel/Text/Right"
@onready var buttons: VBoxContainer = $VBoxContainer
@onready var solve: SolveButton = $"../UI/Footer/SolveControls/Solve"
var extra_moves: Array[Button] = []

func _ready() -> void:
	for row in buttons.get_children():
		if row is not HBoxContainer or row.get_child_count() == 0:
			continue
		var face: String = row.get_child(0).text
		for base in [face.to_lower(), "M" + face]:
			for suffix in ["", "'", "2"]:
				var button := Button.new()
				button.text = base + suffix
				button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
				button.size_flags_vertical = Control.SIZE_EXPAND_FILL
				row.add_child(button)
				extra_moves.append(button)
		for button in row.get_children():
			button.pressed.connect(on_move_button_pressed.bind(button))
	visible = false


func on_move_button_pressed(button: Button):
	solve.moves.append(button.text)
	solve.update_move_labels()


func _on_close_pressed() -> void:
	_on_rotations_pressed()

func _on_rotations_pressed() -> void:
	if not visible and (solve.is_solving or G.cube.is_rotating()):
		return
	visible = !visible
	if visible:
		for button in extra_moves:
			button.visible = G.cube.size == 4
		solve.set_moves([])
		right.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	else:
		right.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT


func _on_backspace_pressed() -> void:
	if solve.moves.size() > solve.move_cursor:
		solve.moves.remove_at(solve.moves.size() - 1)
		solve.update_move_labels()
