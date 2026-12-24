import type { OrbLab } from "./orb-types.ts"

export const ORB_VERTEX_SHADER =
	"#version 300 es\nvoid main() {\n  vec2 p = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));\n  gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);\n}"

export const ORB_FRAGMENT_SHADER = [
	"#version 300 es",
	"precision highp float;",
	"precision highp int;",
	"uniform vec2 uRes; uniform float uPhase; uniform vec3 uLab[4]; uniform float uCount; uniform float uScaleN;",
	"uniform float uFlow; uniform float uTurb; uniform float uShift; uniform float uBalance; uniform float uChroma;",
	"uniform float uContrast; uniform float uRim; uniform float uSpec; uniform float uInner; uniform float uShading;",
	"uniform float uRefract; uniform float uIrid; uniform float uAberr; uniform float uGrain; uniform float uSoft;",
	"uniform float uWobble; uniform float uGlow; uniform vec3 uLight;",
	"out vec4 fragColor;",
	"const float TAU = 6.28318530718; const float RAD = 0.86; const float RMAX = 1.0 / RAD;",
	"uint hashU(uint x) { x ^= x >> 16; x *= 0x85EBCA6Bu; x ^= x >> 13; x *= 0xC2B2AE35u; x ^= x >> 16; return x; }",
	"uint hashU2(uvec2 p) { return hashU(p.x * 0x9E3779B9u ^ hashU(p.y)); }",
	"uint hashU3(uvec3 p) { return hashU(p.x * 0x9E3779B9u ^ hashU(p.y) ^ hashU(p.z) * 0x27D4EB2Fu); }",
	"float rand2(ivec2 p) { return float(hashU2(uvec2(p + 4096)) >> 8) / 16777216.0; }",
	"float rand3(ivec3 p) { return float(hashU3(uvec3(p + 4096)) >> 8) / 16777216.0; }",
	"float vnoise(vec2 p) { ivec2 i = ivec2(floor(p)); vec2 f = fract(p); vec2 u = f * f * (3.0 - 2.0 * f);",
	"  return mix(mix(rand2(i), rand2(i + ivec2(1, 0)), u.x), mix(rand2(i + ivec2(0, 1)), rand2(i + ivec2(1, 1)), u.x), u.y); }",
	"float fbm(vec2 p) { float s = 0.0, a = 0.5; for (int k = 0; k < 3; k++) { s += a * vnoise(p); p *= 2.03; a *= 0.5; } return s / 0.875; }",
	"vec2 flowField(vec2 p) { float ang = TAU * vnoise(p + 11.3) + uPhase; float mag = 0.35 + 0.65 * vnoise(p + 27.9); return vec2(cos(ang), sin(ang)) * mag; }",
	"vec3 iridesce(vec3 lab, float f) { float a = uIrid * f * -2.2; float c = cos(a), s = sin(a); return vec3(lab.x, c * lab.y - s * lab.z, s * lab.y + c * lab.z); }",
	"vec3 labRamp(float x) { float xx = clamp(x, 0.0, 1.0) * (uCount - 1.0); vec3 c = mix(uLab[0], uLab[1], clamp(xx, 0.0, 1.0));",
	"  c = mix(c, uLab[2], clamp(xx - 1.0, 0.0, 1.0)); c = mix(c, uLab[3], clamp(xx - 2.0, 0.0, 1.0)); return c; }",
	"vec3 paletteLab(float t) { float x = pow(clamp(0.5 + 0.5 * cos(TAU * t), 0.0, 1.0), uBalance); vec3 lab = labRamp(x);",
	"  float ang = TAU * (t * 2.0 + 0.123); lab.yz += 0.17 * uChroma * length(lab.yz) * vec2(sin(ang), cos(ang * 1.37 + 1.1));",
	"  float ch = length(lab.yz); if (ch > 0.33) { lab.yz *= 0.33 / ch; } lab.x = clamp(0.5 + (lab.x - 0.5) * uContrast, 0.0, 1.0); return lab; }",
	"vec3 oklabToLinear(vec3 c) { float l_ = c.x + 0.3963377774 * c.y + 0.2158037573 * c.z; float m_ = c.x - 0.1055613458 * c.y - 0.0638541728 * c.z;",
	"  float s_ = c.x - 0.0894841775 * c.y - 1.2914855480 * c.z; vec3 lms = vec3(l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);",
	"  return mat3(4.0767416621, -1.2684380046, -0.0041960863, -3.3077115913, 2.6097574011, -0.7034186147, 0.2309699292, -0.3413193965, 1.7076147010) * lms; }",
	"vec3 linearToSrgb(vec3 c) { c = clamp(c, 0.0, 1.0); vec3 lo = c * 12.92; vec3 hi = 1.055 * pow(max(c, 1e-5), vec3(1.0 / 2.4)) - 0.055; return mix(lo, hi, step(0.0031308, c)); }",
	"void main() {",
	"  vec2 uv = (gl_FragCoord.xy * 2.0 - uRes) / min(uRes.x, uRes.y); uv /= RAD;",
	"  if (uWobble > 0.0) { float r0 = length(uv); float th = atan(uv.y, uv.x + 1e-6);",
	"    float wob = 0.60 * sin(3.0 * th + uPhase) + 0.40 * sin(5.0 * th - 2.0 * uPhase) + 0.25 * sin(7.0 * th + 3.0 * uPhase);",
	"    uv *= 1.0 - uWobble * 0.055 * wob * smoothstep(0.0, 0.5, r0); }",
	"  float r = length(uv); vec2 pd = uv / max(r, 1.0); float z = sqrt(max(1.0 - dot(pd, pd), 0.0)); vec3 n = vec3(pd, z);",
	"  vec2 p0 = (pd - n.xy * uRefract) * uScaleN; vec2 p1 = p0 + uFlow * flowField(p0); vec2 p2 = p1 + uTurb * flowField(p1 * 1.7 + 5.2);",
	"  float t = mix(0.5, fbm(p2 + 3.7), 1.35) + uShift; float fres3 = pow(1.0 - n.z, 3.0); vec3 lab = iridesce(paletteLab(t), fres3);",
	"  vec3 base; if (uAberr > 0.001) { float d = uAberr * 0.05 * r * r;",
	"    base = vec3(oklabToLinear(iridesce(paletteLab(t - d), fres3)).r, oklabToLinear(lab).g, oklabToLinear(iridesce(paletteLab(t + d), fres3)).b);",
	"  } else { base = oklabToLinear(lab); }",
	"  base = max(base, 0.0); vec3 L = normalize(uLight); vec3 col = mix(base, vec3(clamp(dot(n, L), 0.0, 1.0)), uShading);",
	"  vec2 op = pd + L.xy * 0.45; col += uInner * exp(-dot(op, op) * 2.2) * base;",
	"  vec3 half_ = normalize(L + vec3(0.0, 0.0, 1.0)); col += pow(1.0 - n.z, 8.0) * uRim + pow(max(dot(n, half_), 0.0), 24.3) * uSpec;",
	"  vec3 lit = linearToSrgb(col); vec3 flat_ = linearToSrgb(base);",
	"  float w = max(uSoft, 1.5 * fwidth(r)); float body = 1.0 - smoothstep(1.0 - w, 1.0, r);",
	"  float glowF = uGlow * exp(-max(r - 1.0, 0.0) * 20.0); glowF *= 1.0 - smoothstep(0.45, 1.0, (r - 1.0) / (RMAX - 1.0));",
	"  float alpha = clamp(body + glowF * (1.0 - body), 0.0, 1.0); vec3 outCol = mix(flat_, lit, body);",
	"  int frame = int(uPhase / TAU * 24.0); outCol += (rand3(ivec3(ivec2(gl_FragCoord.xy), frame)) - 0.5) * (uGrain * 0.1 + 1.0 / 255.0);",
	"  outCol = clamp(outCol, 0.0, 1.0); fragColor = vec4(outCol * alpha, alpha);",
	"}",
].join("\n")

export interface OrbShaderConfig {
	aberration: number
	balance: number
	blobScale: number
	chroma: number
	contrast: number
	duration: number
	flow: number
	glow: number
	grain: number
	inner: number
	iridescence: number
	lightX: number
	lightY: number
	refraction: number
	rim: number
	shading: number
	shift: number
	softness: number
	specular: number
	turbulence: number
	wobble: number
}

export const ORB_SHADER_DEFAULTS: OrbShaderConfig = {
	aberration: 0.8,
	balance: 0.5,
	blobScale: 3,
	chroma: 1,
	contrast: 1,
	duration: 7,
	flow: 0.6,
	glow: 0,
	grain: 0.6,
	inner: 0.38,
	iridescence: 0,
	lightX: -0.6,
	lightY: -1,
	refraction: 0.25,
	rim: 1.3,
	shading: 0.05,
	shift: 0.23,
	softness: 0.005,
	specular: 0.2,
	turbulence: 0.4,
	wobble: 0,
}

export const ORB_UNIFORM_NAMES = [
	"uAberr",
	"uBalance",
	"uChroma",
	"uContrast",
	"uCount",
	"uFlow",
	"uGlow",
	"uGrain",
	"uInner",
	"uIrid",
	"uLab",
	"uLight",
	"uPhase",
	"uRefract",
	"uRes",
	"uRim",
	"uScaleN",
	"uShading",
	"uShift",
	"uSoft",
	"uSpec",
	"uTurb",
	"uWobble",
] as const

export type OrbUniformName = (typeof ORB_UNIFORM_NAMES)[number]

export type OrbScalarUniform = Exclude<OrbUniformName, "uLab" | "uLight" | "uPhase" | "uRes">

export interface OrbUniformValues {
	scalars: Record<OrbScalarUniform, number>
	lab: Float32Array
	light: [number, number, number]
}

const MAX_STOPS = 4
const NEUTRAL_LAB: OrbLab = [1, 0, 0]
const LIGHT_Z = 0.65

export function computeOrbUniforms(
	config: OrbShaderConfig,
	stops: readonly OrbLab[],
): OrbUniformValues {
	const used = stops.slice(0, MAX_STOPS)
	const lab = new Float32Array(MAX_STOPS * 3)
	for (let index = 0; index < MAX_STOPS; index += 1) {
		const stop = used[Math.min(index, used.length - 1)] ?? NEUTRAL_LAB
		lab.set(stop, index * 3)
	}
	return {
		lab,
		light: [config.lightX, config.lightY, LIGHT_Z],
		scalars: {
			uAberr: config.aberration,
			uBalance: 5 ** ((0.5 - config.balance) * 2),
			uChroma: config.chroma,
			uContrast: config.contrast,
			uCount: Math.max(2, Math.min(used.length, MAX_STOPS)),
			uFlow: config.flow,
			uGlow: config.glow,
			uGrain: config.grain,
			uInner: config.inner,
			uIrid: config.iridescence,
			uRefract: config.refraction,
			uRim: config.rim,
			uScaleN: 1.45 / Math.max(config.blobScale, 0.05),
			uShading: config.shading,
			uShift: config.shift,
			uSoft: config.softness,
			uSpec: config.specular,
			uTurb: config.turbulence,
			uWobble: config.wobble,
		},
	}
}
