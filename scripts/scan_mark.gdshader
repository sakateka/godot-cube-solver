shader_type spatial;
render_mode unshaded, blend_mix, depth_draw_never;

uniform vec4 tint : source_color;
uniform float strength = 0.0;
varying vec3 local_position;

void vertex() {
	local_position = VERTEX;
}

void fragment() {
	// BoxMesh uses an atlas. Measure from the centre of the sticker instead.
	vec3 p = abs(local_position);
	float edge = max(p.x, max(p.y, p.z));
	ALBEDO = tint.rgb * mix(0.10, 1.0, smoothstep(0.38, 0.40, edge));
	ALPHA = strength * mix(0.10, 1.0, smoothstep(0.36, 0.38, edge));
}
