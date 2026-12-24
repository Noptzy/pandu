import { ORB_SHADER_DEFAULTS, type OrbShaderConfig } from "./orb-shader.ts"
import type { OrbState } from "./orb-types.ts"

const EYE = { offset: 16, y: 44, w: 11, h: 26, r: 5.5 } as const

interface EyeShape {
	h: number
	w: number
	rot: number
	dy: number
}

interface Expression {
	left: EyeShape
	right: EyeShape
}

export interface EyeLayout {
	key: "left" | "right"
	x: number
	y: number
	width: number
	height: number
	rx: number
	transform: string
	origin: string
}

const eye = (h: number, w = 1, rot = 0, dy = 0): EyeShape => ({ h, w, rot, dy })

const symmetric = (h: number, w = 1, rot = 0, dy = 0): Expression => ({
	left: eye(h, w, rot, dy),
	right: eye(h, w, 0 - rot, dy),
})

export const EXPRESSIONS = {
	alert: symmetric(1.2, 1.05, 0, -1),
	content: symmetric(0.16, 1.25, 0, 2),
	cross: symmetric(0.85, 1, 18),
	focused: symmetric(0.55, 1.05),
	neutral: symmetric(1),
	doubtful: { left: eye(1, 1), right: eye(0.45, 1.1, -14) },
	surprised: symmetric(0.5, 0.55, 0, -3),
} as const satisfies Record<string, Expression>

export type ExpressionName = keyof typeof EXPRESSIONS

export const STATE_EXPRESSION: Record<OrbState, ExpressionName> = {
	idle: "neutral",
	listening: "alert",
	thinking: "doubtful",
	streaming: "focused",
	done: "content",
	error: "cross",
}

export const DEFAULT_BALANCE = 0.62

function layoutEye(key: EyeLayout["key"], side: -1 | 1, shape: EyeShape): EyeLayout {
	const width = EYE.w * shape.w
	const height = Math.max(EYE.h * shape.h, 0.5)
	const x = 50 + side * EYE.offset - width / 2
	const y = EYE.y + (EYE.h - height) / 2 + shape.dy
	const centerX = x + width / 2
	const centerY = y + height / 2
	return {
		key,
		x,
		y,
		width,
		height,
		rx: Math.min(EYE.r * shape.w, height / 2),
		transform: `rotate(${shape.rot} ${centerX} ${centerY})`,
		origin: `${centerX}px ${centerY}px`,
	}
}

export function eyeLayouts(state: OrbState): [EyeLayout, EyeLayout] {
	const expression: Expression = EXPRESSIONS[STATE_EXPRESSION[state] ?? "neutral"]
	return [layoutEye("left", -1, expression.left), layoutEye("right", 1, expression.right)]
}

export function shaderConfigFor(state: OrbState, balance: number): OrbShaderConfig {
	return {
		...ORB_SHADER_DEFAULTS,
		balance,
		flow: state === "thinking" ? 0.95 : state === "done" ? 0.3 : 0.6,
		turbulence: state === "thinking" ? 0.8 : 0.4,
	}
}
