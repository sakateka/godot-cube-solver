extends Button

@onready var solve: SolveButton = $"../Solve"

func _on_pressed() -> void:
	if G.cube.is_rotating() or solve.is_solving or solve.move_cursor == 0:
		return
	solve.move_cursor -= 1
	var move: String = solve.moves[solve.move_cursor]
	if not move.ends_with("2"):
		if move.ends_with("'"):
			move = move.trim_suffix("'")
		else:
			move += "'"
	solve.update_move_labels()
	G.cube.rotate_layer(move)
