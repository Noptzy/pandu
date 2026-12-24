import { createStore } from "@tanstack/react-store"

const MAX_SECONDS = 300
const TICK_MS = 250

export type Cooldown = ReturnType<typeof createCooldown>

export function createCooldown() {
	const store = createStore({ remaining: 0 })
	let timer: ReturnType<typeof setInterval> | undefined
	let until = 0

	function stop(): void {
		clearInterval(timer)
		timer = undefined
	}

	function tick(): void {
		const remaining = Math.max(0, Math.ceil((until - Date.now()) / 1000))
		store.setState(() => ({ remaining }))
		if (remaining === 0) stop()
	}

	function start(seconds: number): void {
		stop()
		const wait = Number.isFinite(seconds) ? Math.min(MAX_SECONDS, Math.max(0, seconds)) : 0
		until = Date.now() + wait * 1000
		tick()
		if (store.get().remaining > 0) timer = setInterval(tick, TICK_MS)
	}

	function clear(): void {
		stop()
		store.setState(() => ({ remaining: 0 }))
	}

	return { store, start, clear }
}
