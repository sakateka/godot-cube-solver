extends Node3D

@export var cube: Node3D
@onready var camera: Camera3D = $Camera3D
@onready var vertical_fov := camera.fov

const ROTATION_SPEED = 0.005
# Allow room for the cube's diagonal when a corner faces the screen edge.
const MIN_HORIZONTAL_FOV = 24.0


func _ready() -> void:
	if OS.has_feature("android"):
		get_viewport().size_changed.connect(_layout_android)
		_layout_android()


func _layout_android() -> void:
	var viewport := get_viewport()
	var size := viewport.get_visible_rect().size
	if size.x <= 0 or size.y <= 0:
		return
	camera.fov = maxf(vertical_fov, Projection.get_fovy(MIN_HORIZONTAL_FOV, size.y / size.x))

	var safe_area := Rect2(DisplayServer.get_display_safe_area())
	if not safe_area.has_area():
		return
	var bounds := viewport.get_screen_transform().affine_inverse() * safe_area
	$Control.offset_left = bounds.position.x
	$Control.offset_top = bounds.position.y
	$Control.offset_right = bounds.end.x - size.x
	$Control.offset_bottom = bounds.end.y - size.y


func _unhandled_input(event):
	if event is InputEventScreenDrag and $Control/UI/Footer.visible:
		cube.rotate_x(event.relative.y * ROTATION_SPEED)
		cube.rotate_y(event.relative.x * ROTATION_SPEED)
