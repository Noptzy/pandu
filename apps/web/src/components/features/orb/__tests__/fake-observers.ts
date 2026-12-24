import { vi } from "vitest"

export function installFakeObservers() {
	const resizers: {
		callback: () => void
		observe: ReturnType<typeof vi.fn>
		disconnect: ReturnType<typeof vi.fn>
	}[] = []
	const watchers: {
		callback: (entries: { isIntersecting: boolean }[]) => void
		options: IntersectionObserverInit | undefined
		observe: ReturnType<typeof vi.fn>
		disconnect: ReturnType<typeof vi.fn>
	}[] = []

	class FakeResizeObserver {
		observe = vi.fn()
		disconnect = vi.fn()
		callback: () => void
		constructor(callback: () => void) {
			this.callback = callback
			resizers.push(this)
		}
	}

	class FakeIntersectionObserver {
		observe = vi.fn()
		disconnect = vi.fn()
		callback: (entries: { isIntersecting: boolean }[]) => void
		options: IntersectionObserverInit | undefined
		constructor(
			callback: (entries: { isIntersecting: boolean }[]) => void,
			options?: IntersectionObserverInit,
		) {
			this.callback = callback
			this.options = options
			watchers.push(this)
		}
	}

	vi.stubGlobal("ResizeObserver", FakeResizeObserver)
	vi.stubGlobal("IntersectionObserver", FakeIntersectionObserver)
	return { resizers, watchers }
}

export function stubReducedMotion(initial: boolean) {
	const listeners = new Set<() => void>()
	const query = {
		matches: initial,
		addEventListener: (_type: string, listener: () => void) => listeners.add(listener),
		removeEventListener: (_type: string, listener: () => void) => listeners.delete(listener),
	}
	vi.stubGlobal(
		"matchMedia",
		vi.fn(() => query),
	)
	return {
		set(matches: boolean) {
			query.matches = matches
			for (const listener of listeners) listener()
		},
		listeners: () => listeners.size,
	}
}

export function stubVisibility(initial: "visible" | "hidden") {
	let state = initial
	Object.defineProperty(document, "visibilityState", { configurable: true, get: () => state })
	return {
		set(next: "visible" | "hidden") {
			state = next
			document.dispatchEvent(new Event("visibilitychange"))
		},
		restore() {
			Reflect.deleteProperty(document, "visibilityState")
		},
	}
}

export function stubAnimate() {
	const animate = vi.fn((_keyframes: unknown[], _options: KeyframeAnimationOptions) => ({
		onfinish: null,
	}))
	Object.defineProperty(Element.prototype, "animate", {
		configurable: true,
		writable: true,
		value: animate,
	})
	return {
		animate,
		restore() {
			Reflect.deleteProperty(Element.prototype, "animate")
		},
	}
}
