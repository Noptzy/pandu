import type { Position } from "../map-types.ts"

export function ringContains(ring: readonly Position[], point: Position): boolean {
	let inside = false
	for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
		const [xi, yi] = ring[i] as Position
		const [xj, yj] = ring[j] as Position
		if (
			yi > point[1] !== yj > point[1] &&
			point[0] < ((xj - xi) * (point[1] - yi)) / (yj - yi) + xi
		) {
			inside = !inside
		}
	}
	return inside
}
