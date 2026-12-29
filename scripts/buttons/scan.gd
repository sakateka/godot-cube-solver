extends TextureButton


func _on_pressed() -> void:
	var solve: SolveButton = $"../../SolveControls/Solve"
	var ui := $"../../.."
	if solve.is_solving or G.cube.is_rotating() or $"../../../../PanelContainer".visible:
		return
	var scanner = ui.get_node_or_null("Scanner")
	if scanner != null:
		if scanner.finished:
			scanner.retake_face()
		return
	scanner = preload("res://scenes/scanner.tscn").instantiate()
	ui.add_child(scanner)
	scanner.open()
