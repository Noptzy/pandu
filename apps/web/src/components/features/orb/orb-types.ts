export const ORB_STATES = ["idle", "listening", "thinking", "streaming", "done", "error"] as const

export type OrbState = (typeof ORB_STATES)[number]

export type OrbLab = readonly [number, number, number]

export type OrbRgb = readonly [number, number, number]

export interface OrbColors {
	body: string
	edge: string
	feature: string
}

export interface OrbFaceProps {
	state?: OrbState
	size?: number | string
	label?: string
	gaze?: boolean
	balance?: number
	colors?: Partial<OrbColors>
	className?: string
}

export interface GazePoint {
	x: number
	y: number
}
