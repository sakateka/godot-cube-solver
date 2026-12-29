shader_type spatial;
render_mode unshaded, cull_disabled;

uniform sampler2D camera_image : source_color, filter_linear;
uniform vec2 cell_origin;
uniform float cell_width;
uniform float strength = 0.0;
uniform vec4 idle_color : source_color = vec4(0.412, 0.412, 0.412, 1.0);
uniform vec3 right_axis;
uniform vec3 down_axis;
uniform vec4 detected : source_color;
varying vec2 tile_uv;

void vertex() {
	tile_uv = 0.5 + vec2(dot(VERTEX, right_axis), dot(VERTEX, down_axis));
}

void fragment() {
	vec3 rgb = texture(camera_image, cell_origin + tile_uv * cell_width).rgb;
	float radius = length(tile_uv - 0.5);
	if (detected.a > 0.0 && radius < 0.135) {
		rgb = radius < 0.11 ? detected.rgb : vec3(0.01);
	}
	ALBEDO = mix(idle_color.rgb, rgb, strength);
}
