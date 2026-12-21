extends Button

@onready var solve: SolveButton = $"../Solve"

func _on_pressed() -> void:
	if G.cube.is_rotating() or solve.is_solving or solve.move_cursor >= solve.moves.size():
		return
	var move: String = solve.moves[solve.move_cursor]
	solve.move_cursor += 1
	solve.update_move_labels()
	G.cube.rotate_layer(move)
