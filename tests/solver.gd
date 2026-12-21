extends SceneTree

const OLL := "r2 B2 U2 l U2 r' U2 r U2 F2 r F2 l' B2 r2"
const PLL := "MR2 U2 MR2 u2 MR2 u2 U2"
const MIXED := "r U F2 l' D2 R B u2 L' f D R2 U' F l2 B' D2 r' U2 F"

var failures := 0


func _initialize() -> void:
	call_deferred("run_checks")


func check(condition: bool, message: String) -> void:
	if not condition:
		failures += 1
		printerr("FAIL: ", message)


func wait_for_result(solver: CubeSolver) -> Dictionary:
	var deadline := Time.get_ticks_msec() + 5000
	while Time.get_ticks_msec() < deadline:
		var result := solver.poll()
		if not result.is_empty():
			return result
		await process_frame
	return {"status": "timeout"}


func run_checks() -> void:
	var scene = load("res://scenes/main.tscn").instantiate()
	root.add_child(scene)
	await process_frame
	var solver := CubeSolver.new()
	for size in [3, 4]:
		var model = load("res://tests/stickers.gd").new(scene.get_node("Cube"), size)
		var solved: String = model.solved
		var result := CubeSolver.solve(solved, size)
		check(result.status == "ok" and result.moves.is_empty(), "solved %d" % size)
		for invalid in ["U".repeat(solved.length()), solved.substr(1), "." + solved.substr(1)]:
			check(CubeSolver.solve(invalid, size).status == "invalid", "invalid colors %d" % size)
		var mirrored := solved.split("")
		var index: int = size * size
		mirrored[index - 1] = "R"
		mirrored[index] = "U"
		check(CubeSolver.solve("".join(mirrored), size).status == "invalid", "mirrored corner %d" % size)

		var scrambles := ["R U F2 D' B2", "R U F2 L' D2 R B U2 L' F D R2 U' F L2 B' D2 R' U2 F"]
		if size == 4:
			scrambles.append_array([OLL, PLL, OLL + " " + PLL + " R U", "r", "R U F2 r' U2", MIXED])
		for sequence in scrambles:
			var input: String = model.replay(solved, sequence.split(" "))
			result = CubeSolver.solve(input, size)
			check(result.status == "ok" and model.is_solved(model.replay(input, result.moves)), sequence)

		var scrambled: String = model.replay(solved, scrambles.back().split(" "))
		check(solver.start(scrambled, size), "start %d" % size)
		check(not solver.start(scrambled, size), "one job at a time")
		solver.cancel()
		result = await wait_for_result(solver)
		check(result.status == "cancelled", "cancel %d" % size)
		check(solver.start(scrambled, size), "restart %d" % size)
		result = await wait_for_result(solver)
		check(result.status == "ok" and model.is_solved(model.replay(scrambled, result.moves)), "reuse %d" % size)
	print("Solver checks: ", "PASS" if failures == 0 else "%d failures" % failures)
	scene.queue_free()
	quit(0 if failures == 0 else 1)
