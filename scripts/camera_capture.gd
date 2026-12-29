extends SubViewport

# Render once into a square, so the preview and sampler share exactly the same
# crop, sensor orientation and YCbCr conversion.
signal frame_ready(image: Image)
signal failed(message: String)

var feed: CameraFeed
var surface := TextureRect.new()
var shader_material := ShaderMaterial.new()
var waiting := false
var sampling := true
var last_frame := 0
var fresh := false
var last_sample := 0
var format := CameraFeed.FEED_NOIMAGE


func _ready() -> void:
	size = Vector2i(480, 480)
	disable_3d = true
	render_target_update_mode = SubViewport.UPDATE_DISABLED
	shader_material.shader = preload("res://scripts/camera.gdshader")
	surface.material = shader_material
	surface.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	surface.size = Vector2(size)
	add_child(surface)
	set_process(false)


func start() -> void:
	if OS.has_feature("android") and not OS.request_permission("CAMERA"):
		waiting = true
		get_tree().on_request_permissions_result.connect(_permission_result)
		return
	_open()


func _permission_result(permission: String, granted: bool) -> void:
	if not permission.ends_with("CAMERA"):
		return
	get_tree().on_request_permissions_result.disconnect(_permission_result)
	waiting = false
	if granted:
		_open()
	else:
		failed.emit("Allow camera access in Settings or enter colors by hand.")


func _open() -> void:
	last_frame = Time.get_ticks_msec()
	CameraServer.monitoring_feeds = true
	set_process(true)


func _activate() -> void:
	var feeds := CameraServer.feeds()
	if feeds.is_empty():
		return
	feed = feeds[0]
	for device in feeds:
		if device.get_position() == CameraFeed.FEED_BACK:
			feed = device
			break
	var formats := feed.formats
	if not formats.is_empty():
		var best := 0
		var distance := INF
		for i in formats.size():
			var diff := absf(formats[i].width - 640) + absf(formats[i].height - 480)
			if diff < distance:
				best = i
				distance = diff
		if not feed.set_format(best, {"output": "rgb"}):
			_error()
			return
	var texture := CameraTexture.new()
	texture.camera_feed_id = feed.get_id()
	surface.texture = texture
	feed.frame_changed.connect(_new_frame)
	feed.feed_is_active = true
	if not feed.feed_is_active:
		if OS.has_feature("ios") or OS.has_feature("macos"):
			# The first activation starts an asynchronous Apple permission prompt.
			await get_tree().create_timer(1.0).timeout
			if feed != null and not feed.feed_is_active:
				feed.feed_is_active = true
		else:
			_error()


func _new_frame() -> void:
	last_frame = Time.get_ticks_msec()
	fresh = true
	var kind := feed.get_datatype()
	if format == kind:
		return
	format = kind
	if kind == CameraFeed.FEED_YCBCR_SEP:
		var chroma := CameraTexture.new()
		chroma.camera_feed_id = feed.get_id()
		chroma.which_feed = CameraServer.FEED_CBCR_IMAGE
		shader_material.set_shader_parameter("chroma", chroma)
	shader_material.set_shader_parameter("separate", kind == CameraFeed.FEED_YCBCR_SEP)
	shader_material.set_shader_parameter("packed_yuv", kind == CameraFeed.FEED_YCBCR)
	render_target_update_mode = SubViewport.UPDATE_ALWAYS


func _process(_delta: float) -> void:
	var now := Time.get_ticks_msec()
	if now - last_frame > 6000:
		_error()
		return
	if feed == null:
		_activate()
		return
	if not sampling or not fresh or now - last_sample < 100:
		return
	fresh = false
	last_sample = now
	shader_material.set_shader_parameter("rotation", feed.feed_transform.get_rotation())
	var image := get_texture().get_image()
	if image != null and not image.is_empty():
		frame_ready.emit(image)


func _error() -> void:
	stop()
	failed.emit("No camera image. Check permissions and close other camera apps.")


func stop() -> void:
	if waiting:
		get_tree().on_request_permissions_result.disconnect(_permission_result)
		waiting = false
	set_process(false)
	render_target_update_mode = SubViewport.UPDATE_DISABLED
	if feed != null:
		if feed.frame_changed.is_connected(_new_frame):
			feed.frame_changed.disconnect(_new_frame)
		feed.feed_is_active = false
		feed = null
	surface.texture = null
	shader_material.set_shader_parameter("chroma", null)
	format = CameraFeed.FEED_NOIMAGE
	fresh = false
	CameraServer.monitoring_feeds = false


func _exit_tree() -> void:
	stop()
