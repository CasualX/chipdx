#version unified 330 core, 300 es

#ifdef GLSL_ES
precision highp float;
#endif

#ifdef VERTEX_SHADER
in vec3 a_pos;
in vec2 a_texcoord;
in vec4 a_color;
#endif

VARYING vec4 v_color;
VARYING vec2 v_texcoord;
VARYING vec3 v_worldpos;

uniform sampler2D u_tex;
uniform mat4 u_transform;
uniform float u_greyscale;
uniform sampler2D u_shadow_map;
uniform mat4 u_light_matrix;
uniform float u_shadow_bias;
uniform vec3 u_shadow_tint;
uniform vec2 u_vision_center;
uniform float u_vision_half_extent;
uniform sampler2D u_environment_map;
uniform vec2 u_environment_uv_scale;

const float VISION_FADE_WIDTH = 16.0;
const vec3 VISION_FADE_COLOR = vec3(0.0, 6.0 / 255.0, 0.0);

vec3 srgbToLinear(vec3 c) {
	return mix(c / 12.92, pow((c + 0.055) / 1.055, vec3(2.4)), step(0.04045, c));
}

vec4 srgbToLinear(vec4 c) {
	return vec4(srgbToLinear(c.rgb), c.a);
}

#ifdef VERTEX_SHADER
void main() {
	v_color = srgbToLinear(a_color);
	v_texcoord = a_texcoord / vec2(textureSize(u_tex, 0));
	v_worldpos = a_pos;
	gl_Position = u_transform * vec4(a_pos, 1.0);
}
#endif

#ifdef FRAGMENT_SHADER
uniform int u_water_surface;
uniform vec2 u_ice_shine;
out vec4 FragColor;

vec4 sample_pixelart(sampler2D tex, vec2 uv) {
	vec2 texels = uv * vec2(textureSize(tex, 0));
	vec2 sample_texels;
	#ifdef PIXELART_CRISPY
		sample_texels = floor(texels) + 0.5;
	#else
		vec2 seam = floor(texels + 0.5);
		vec2 footprint = max(fwidth(texels), vec2(1e-6));
		sample_texels = seam + clamp((texels - seam) / footprint, -0.5, 0.5);
	#endif
	return texture(tex, sample_texels / vec2(textureSize(tex, 0)));
}

vec3 shade_ice(vec3 sprite, vec4 edges) {
	const float ICE_EFFECT_STRENGTH = 0.25;
	const vec3 BASE_ICE = vec3(0.0, 1.0, 1.0);

	// Recolor the cyan, teal and white pixels while preserving the gray corner rails.
	float ice = max(smoothstep(0.0, 0.21, sprite.g - sprite.r), smoothstep(0.54, 1.0, sprite.g));
	vec2 pixel = floor(v_worldpos.xy);
	vec2 tile = mod(pixel, 32.0);
	vec4 dist = mix(vec4(32.0), vec4(tile, 31.0 - tile), edges);
	float light_side = min(dist.x, dist.y);
	float dark_side = min(dist.z, dist.w);

	// Break up the reflection into narrow and wide pixel bands.
	float band = mod(pixel.x + pixel.y - u_ice_shine.x, u_ice_shine.y);
	vec3 frost = BASE_ICE;
	if (band < 4.0) frost = vec3(0.32, 1.0, 1.0);
	else if (band < 18.0) frost = vec3(0.12, 1.0, 1.0);
	else if (band < 23.0) frost = vec3(0.04, 1.0, 1.0);
	else if (band < 25.0) frost = vec3(0.38, 1.0, 1.0);
	else if (band > 98.0) frost = vec3(0.0, 0.72, 0.72);
	else if (band > 70.0 && band < 78.0) frost = vec3(0.04, 1.0, 1.0);

	if (light_side < 1.0) frost = vec3(0.94, 1.0, 1.0);
	else if (light_side < 2.0) frost = vec3(0.32, 1.0, 1.0);
	else if (dark_side < 1.0) frost = vec3(0.0, 0.16, 0.16);
	else if (dark_side < 2.0) frost = vec3(0.0, 0.48, 0.48);
	frost = mix(BASE_ICE, frost, ICE_EFFECT_STRENGTH);

	// Keep the MS sprite's teal scratches and white highlights on the cyan sheet.
	frost *= sprite.g;
	frost = mix(frost, vec3(1.0), sprite.r);

	// A fixed spot on each tile catches the light as the reflection passes.
	vec2 cell = floor(pixel / 32.0);
	vec2 spot = 6.0 + mod(vec2(7.0, 11.0) * cell.x + vec2(13.0, 3.0) * cell.y, 20.0);
	vec2 d = tile - spot;
	float flash = abs(band - d.x - d.y - 10.0);
	float arm = 3.0 - flash;
	if (min(abs(d.x), abs(d.y)) == 0.0 && max(abs(d.x), abs(d.y)) <= arm) {
		frost = mix(frost, vec3(1.0), ICE_EFFECT_STRENGTH);
	}
	return mix(sprite, frost, ice);
}

vec3 illuminate(vec3 color) {
	if (u_environment_uv_scale.x > 0.0) {
		vec3 light = texture(u_environment_map, v_worldpos.xy * u_environment_uv_scale).rgb;
		float ground_weight = 1.0 - 0.45 * smoothstep(0.0, 32.0, v_worldpos.z);
		// Limit the contribution to the remaining headroom in each channel.
		vec3 response = min(0.015 + 0.63 * color, 1.0 - color);
		color += light * response * ground_weight;
	}
	return min(color, 1.0);
}

void main() {
	vec4 color = sample_pixelart(u_tex, v_texcoord);
	if (color.a < 0.2) {
		discard;
	}
	vec2 delta = abs(v_worldpos.xy - u_vision_center);
	if (delta.x > u_vision_half_extent || delta.y > u_vision_half_extent) {
		discard;
	}
	vec2 edge_dist = u_vision_half_extent - delta;
	vec2 edge_t = clamp(edge_dist / VISION_FADE_WIDTH, 0.0, 1.0);
	vec2 edge_fade_axis = 1.0 - pow(1.0 - edge_t, vec2(3.0));
	float edge_fade = edge_fade_axis.x * edge_fade_axis.y;

	if (u_ice_shine.y > 0.0) {
		color.rgb = shade_ice(color.rgb, v_color);
	} else {
		color = clamp(v_color * color, 0.0, 1.0);
	}
	if (u_water_surface != 0) {
		// The water palette has white crests, cyan water and blue troughs.
		color.a *= 0.21 + 0.30 * color.r + 0.14 * (1.0 - color.g);
		// Hide the background where the submerged floor crosses the vision limit.
		color.a = mix(1.0, color.a, edge_fade);
	}

	float grey = dot(color.rgb, vec3(0.2126, 0.7152, 0.0722));
	color.rgb = mix(color.rgb, vec3(grey), u_greyscale);

	vec4 light_clip = u_light_matrix * vec4(v_worldpos, 1.0);
	vec3 light_ndc = light_clip.xyz / light_clip.w;
	vec2 light_uv = light_ndc.xy * 0.5 + 0.5;

	if (light_uv.x < 0.0 || light_uv.x > 1.0 || light_uv.y < 0.0 || light_uv.y > 1.0) {
		color.rgb = mix(VISION_FADE_COLOR, illuminate(color.rgb), edge_fade);
		FragColor = color;
		return;
	}

	float current_depth = light_ndc.z * 0.5 + 0.5;
	vec2 texelSize = 1.0 / vec2(textureSize(u_shadow_map, 0));

	float shadow = 0.0;
	for (int x = -1; x <= 1; x++) {
		for (int y = -1; y <= 1; y++) {
			vec2 offset = vec2(float(x), float(y)) * texelSize;
			float depth = texture(u_shadow_map, light_uv + offset).r;
			shadow += current_depth - u_shadow_bias > depth ? 0.0 : 1.0;
		}
	}
	shadow /= 9.0;

	vec3 lit = color.rgb;
	vec3 shaded = color.rgb * u_shadow_tint;
	color.rgb = mix(shaded, lit, shadow);
	color.rgb = mix(VISION_FADE_COLOR, illuminate(color.rgb), edge_fade);

	FragColor = color;
}
#endif
