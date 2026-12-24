const FRAME_MS = 16.7
const MAX_DELTA_MS = 100

export function frameDelta(now: number, last: number): number {
	return last ? Math.min(now - last, MAX_DELTA_MS) : FRAME_MS
}

export function isFrameDue(pending: number, delta: number): boolean {
	return pending >= FRAME_MS - delta * 0.5
}

export function advancePhase(phase: number, pendingMs: number, durationSeconds: number): number {
	return (phase + pendingMs / 1000 / durationSeconds) % 1
}

export interface OrbLoop {
	start(): void
	stop(): void
	isRunning(): boolean
}

export function createOrbLoop(
	onFrame: (radians: number) => void,
	durationSeconds: number,
): OrbLoop {
	let phase = 0
	let pending = 0
	let last = 0
	let handle = 0
	let running = false

	const tick = (now: number) => {
		handle = requestAnimationFrame(tick)
		const delta = frameDelta(now, last)
		last = now
		pending += delta
		if (!isFrameDue(pending, delta)) return
		phase = advancePhase(phase, pending, durationSeconds)
		pending = 0
		onFrame(phase * Math.PI * 2)
	}

	return {
		start() {
			if (running) return
			running = true
			last = 0
			pending = 0
			handle = requestAnimationFrame(tick)
		},
		stop() {
			running = false
			if (handle) cancelAnimationFrame(handle)
			handle = 0
		},
		isRunning: () => running,
	}
}
