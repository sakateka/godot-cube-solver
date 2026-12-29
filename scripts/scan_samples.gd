extends RefCounted

const GRID := 0.84
const REQUIRED := 7
var average := PackedColorArray()
var frames := 0


static func sample(image: Image, side: int) -> PackedColorArray:
	var colors := PackedColorArray()
	var cell := image.get_width() * GRID / side
	var edge := image.get_width() * (1.0 - GRID) / 2.0
	for row in side:
		for col in side:
			var r := PackedFloat32Array()
			var g := PackedFloat32Array()
			var b := PackedFloat32Array()
			# Median of 25 points in the central 40% ignores small highlights and seams.
			for y in range(-2, 3):
				for x in range(-2, 3):
					var pixel := image.get_pixel(int(edge + (col + 0.5 + x * 0.1) * cell),
							int(edge + (row + 0.5 + y * 0.1) * cell))
					r.append(pixel.r)
					g.append(pixel.g)
					b.append(pixel.b)
			r.sort()
			g.sort()
			b.sort()
			colors.append(Color(r[12], g[12], b[12]))
	return colors


static func similar(a: PackedColorArray, b: PackedColorArray, tolerance: float) -> bool:
	if a.size() != b.size():
		return false
	for i in a.size():
		var diff := a[i] - b[i]
		if maxf(absf(diff.r), maxf(absf(diff.g), absf(diff.b))) > tolerance:
			return false
	return true


func update(colors: PackedColorArray) -> bool:
	for color in colors:
		if color.v < 0.16:
			clear()
			return false
	if not similar(average, colors, 0.075):
		average = colors.duplicate()
		frames = 1
	else:
		frames = mini(frames + 1, REQUIRED)
		for i in colors.size():
			average[i] = average[i].lerp(colors[i], 1.0 / frames)
	return frames == REQUIRED


func clear() -> void:
	average.clear()
	frames = 0
