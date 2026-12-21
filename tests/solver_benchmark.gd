# godot --headless --script tests/solver_benchmark.gd -- 1000
extends SceneTree

func _initialize() -> void:
	call_deferred("run")

func scramble(rng: RandomNumberGenerator, size: int) -> PackedStringArray:
	var tokens := PackedStringArray()
	for i in (40 if size == 4 else 25):
		var face := rng.randi_range(0, 17 if size == 4 else 5)
		var base := "URFDLB"[face % 6]
		if face >= 12:
			base = "M" + base
		elif face >= 6:
			base = base.to_lower()
		tokens.append(base + ["", "2", "'"][rng.randi_range(0, 2)])
	return tokens

func run() -> void:
	var args := OS.get_cmdline_user_args()
	var count := 100 if args.is_empty() else int(args[0])
	if count < 1:
		printerr("Expected a positive number of cases per size.")
		quit(1)
		return
	var scene = load("res://scenes/main.tscn").instantiate()
	root.add_child(scene)
	await process_frame
	for size in [3, 4]:
		var model = load("res://tests/stickers.gd").new(scene.get_node("Cube"), size)
		var rng := RandomNumberGenerator.new()
		rng.seed = 420444
		var times := PackedFloat64Array()
		var lengths := PackedInt32Array()
		var over := 0
		var slowest := ""
		var maximum := -1.0
		for i in count:
			var sequence := scramble(rng, size)
			var input: String = model.replay(model.solved, sequence)
			var start := Time.get_ticks_usec()
			var result := CubeSolver.solve(input, size)
			var ms := (Time.get_ticks_usec() - start) / 1000.0
			if result.status != "ok":
				printerr("Solve failed for ", sequence, " ", result)
				quit(1)
				return
			var answer: PackedStringArray = result.moves
			if not model.is_solved(model.replay(input, answer)):
				printerr("Failed replay for ", size, "x", size, " case ", i, " ", sequence)
				quit(1)
				return
			times.append(ms)
			lengths.append(answer.size())
			if ms >= 1000.0:
				over += 1
			if ms > maximum:
				maximum = ms
				slowest = " ".join(sequence)
		var first := times[0]
		times.sort()
		lengths.sort()
		var p95 := ceili(count * 0.95) - 1
		var mean := float(Array(lengths).reduce(func(sum, n): return sum + n)) / count
		print("%dx%d n=%d first=%.2f ms p50=%.2f ms p95=%.2f ms max=%.2f ms >=1s=%d" % [
			size, size, count, first, times[ceili(count * 0.5) - 1], times[p95], maximum, over])
		print("Moves: mean=%.2f p50=%d p95=%d max=%d" % [
			mean, lengths[ceili(count * 0.5) - 1], lengths[p95], lengths[-1]])
		print("Slowest scramble: ", slowest)
	scene.queue_free()
	quit()
