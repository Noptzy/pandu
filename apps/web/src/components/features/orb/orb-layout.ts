import type { CSSProperties } from "react"
import type { OrbColors } from "./orb-types.ts"

const RADIUS_RATIO = 0.86
const FACE_RATIO = 96 / 100

export const DEFAULT_ORB_SIZE = 64

export interface OrbGeometry {
	host: CSSProperties
	body: CSSProperties
}

export function cssSize(size: number | string): string {
	return typeof size === "number" ? `${size}px` : size
}

export function orbGeometry(size: number | string): OrbGeometry {
	const span = (FACE_RATIO / RADIUS_RATIO) * 100
	const inset = (100 - span) / 2
	const dimension = cssSize(size)
	return {
		host: { width: dimension, height: dimension },
		body: { width: `${span}%`, height: `${span}%`, left: `${inset}%`, top: `${inset}%` },
	}
}

export function fallbackBackground(colors: OrbColors): string {
	return `radial-gradient(circle at 34% 30%, ${colors.edge}, ${colors.body} 72%)`
}

export function orbRootProps(label?: string) {
	return label
		? ({ role: "img", "aria-label": label } as const)
		: ({ "aria-hidden": true } as const)
}
