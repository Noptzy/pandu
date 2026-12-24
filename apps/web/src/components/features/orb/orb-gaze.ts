import type { GazePoint, OrbState } from "./orb-types.ts"

export const GAZE = { range: 5.5, falloff: 220, ease: 0.18 } as const

export const GAZE_CENTER: GazePoint = { x: 0, y: 0 }

const SACCADES: readonly (readonly [number, number])[] = [
	[-1, -1],
	[1, -1],
	[-0.6, -0.4],
	[0.8, -0.9],
]

export function saccadeTarget(index: number): GazePoint {
	const [x, y] = SACCADES[index % SACCADES.length] ?? [0, 0]
	return { x: x * GAZE.range, y: y * GAZE.range }
}

export function saccadeDelay(random: number): number {
	return 700 + random * 700
}

export function pointerGaze(dx: number, dy: number): GazePoint {
	const reach = Math.min(1, Math.hypot(dx, dy) / GAZE.falloff) * GAZE.range
	const angle = Math.atan2(dy, dx)
	return { x: Math.cos(angle) * reach, y: Math.sin(angle) * reach }
}

export function easeGaze(current: GazePoint, target: GazePoint): GazePoint {
	return {
		x: current.x + (target.x - current.x) * GAZE.ease,
		y: current.y + (target.y - current.y) * GAZE.ease,
	}
}

export function gazeTransform(point: GazePoint): string {
	return `translate(${point.x.toFixed(2)} ${point.y.toFixed(2)})`
}

export function followsPointer(state: OrbState, enabled: boolean): boolean {
	return enabled && state !== "thinking" && state !== "error"
}

export function recentersOn(state: OrbState): boolean {
	return state !== "thinking" && state !== "error"
}
