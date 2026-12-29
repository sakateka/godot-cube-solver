shader_type canvas_item;
render_mode unshaded;

uniform sampler2D chroma : filter_linear;
uniform bool separate;
uniform bool packed_yuv;
uniform float rotation;

void fragment() {
	vec2 offset = UV - 0.5;
	float c = cos(rotation);
	float s = sin(rotation);
	offset = mat2(vec2(c, -s), vec2(s, c)) * offset;
	vec2 uv = 0.5 + offset * TEXTURE_PIXEL_SIZE / max(TEXTURE_PIXEL_SIZE.x, TEXTURE_PIXEL_SIZE.y);
	vec3 rgb = texture(TEXTURE, uv).rgb;
	if (separate || packed_yuv) {
		vec2 cbcr = (separate ? texture(chroma, uv).rg : rgb.gb) - 0.5;
		rgb = vec3(rgb.r) + vec3(1.402 * cbcr.y, -0.344136 * cbcr.x - 0.714136 * cbcr.y, 1.772 * cbcr.x);
	}
	COLOR = vec4(clamp(rgb, 0.0, 1.0), 1.0);
}
