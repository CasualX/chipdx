#version unified 330 core, 300 es

#ifdef GLSL_ES
precision highp float;
#endif

VARYING vec2 v_offset;
VARYING vec4 v_light;

#ifdef VERTEX_SHADER
in vec3 a_pos;
in vec2 a_texcoord;
in vec4 a_color;
uniform vec2 u_environment_uv_scale;

void main() {
	v_offset = a_texcoord;
	v_light = a_color;
	gl_Position = vec4(a_pos.xy * u_environment_uv_scale * 2.0 - 1.0, 0.0, 1.0);
}
#endif

#ifdef FRAGMENT_SHADER
out vec4 FragColor;

void main() {
	float falloff = max(1.0 - dot(v_offset, v_offset), 0.0);
	FragColor = vec4(v_light.rgb * v_light.a * falloff * falloff, 0.0);
}
#endif
