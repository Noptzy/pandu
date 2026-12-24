import { vi } from "vitest"

export function installFakeFrames() {
	let nextId = 1
	const queue = new Map<number, FrameRequestCallback>()
	vi.stubGlobal("requestAnimationFrame", (callback: FrameRequestCallback) => {
		const id = nextId
		nextId += 1
		queue.set(id, callback)
		return id
	})
	vi.stubGlobal("cancelAnimationFrame", (id: number) => {
		queue.delete(id)
	})
	return {
		pending: () => queue.size,
		flush(time: number) {
			const callbacks = [...queue.values()]
			queue.clear()
			for (const callback of callbacks) callback(time)
		},
	}
}
