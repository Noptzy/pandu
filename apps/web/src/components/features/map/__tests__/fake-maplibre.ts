import { vi } from "vitest"

type Handler = (event?: unknown) => void
type StoredSource = { spec: unknown; setData: ReturnType<typeof vi.fn> }

export class FakeMap {
	static instances: FakeMap[] = []
	static failWith: Error | null = null
	options: Record<string, unknown>
	handlers: Record<string, Handler[]> = {}
	sources = new Map<string, StoredSource>()
	layers = new Map<string, unknown>()
	glyphs: string | undefined = "glyphs"
	canvas = { style: { cursor: "" } }
	addControl = vi.fn()
	addSource = vi.fn((id: string, spec: unknown) => {
		this.sources.set(id, { spec, setData: vi.fn() })
	})
	addLayer = vi.fn((spec: { id: string }, _before?: string) => {
		this.layers.set(spec.id, spec)
	})
	getSource = vi.fn((id: string) => this.sources.get(id))
	getLayer = vi.fn((id: string) => this.layers.get(id))
	getStyle = vi.fn(() => ({
		glyphs: this.glyphs,
		layers: [
			{ id: "road", type: "line" },
			{ id: "place-label", type: "symbol" },
		],
	}))
	setStyle = vi.fn((_style: unknown, _options?: unknown) => {
		this.sources.clear()
		this.layers.clear()
	})
	setFilter = vi.fn()
	setPaintProperty = vi.fn()
	fitBounds = vi.fn()
	resize = vi.fn()
	remove = vi.fn()
	queryRenderedFeatures = vi.fn((): unknown[] => [])
	getCanvas = () => this.canvas

	constructor(options: Record<string, unknown>) {
		if (FakeMap.failWith) throw FakeMap.failWith
		this.options = options
		FakeMap.instances.push(this)
	}

	on(type: string, second: string | Handler, third?: Handler) {
		const key = typeof second === "string" ? `${type}:${second}` : type
		const handler = typeof second === "string" ? third : second
		if (handler) this.handlers[key] = [...(this.handlers[key] ?? []), handler]
		return this
	}

	emit(key: string, payload?: unknown) {
		for (const handler of this.handlers[key] ?? []) handler(payload)
	}

	loadStyle() {
		this.emit("style.load")
	}
}

export class FakePopup {
	static instances: FakePopup[] = []
	html = ""
	options: unknown
	setLngLat = vi.fn(() => this)
	setHTML = vi.fn((html: string) => {
		this.html = html
		return this
	})
	addTo = vi.fn(() => this)
	remove = vi.fn()

	constructor(options: unknown) {
		this.options = options
		FakePopup.instances.push(this)
	}
}

export class FakeMarker {
	static instances: FakeMarker[] = []
	element: HTMLElement
	lngLat: unknown
	setLngLat = vi.fn((lngLat: unknown) => {
		this.lngLat = lngLat
		return this
	})
	addTo = vi.fn(() => this)
	remove = vi.fn()

	constructor(options: { element: HTMLElement }) {
		this.element = options.element
		FakeMarker.instances.push(this)
	}
}

export class FakeNavigationControl {
	options: unknown

	constructor(options: unknown) {
		this.options = options
	}
}

export const setWorkerUrl = vi.fn()

export function resetFakes() {
	FakeMap.failWith = null
	FakeMap.instances = []
	FakePopup.instances = []
	FakeMarker.instances = []
}

export function lastMap(): FakeMap {
	const map = FakeMap.instances.at(-1)
	if (!map) throw new Error("map belum dibuat")
	return map
}

export {
	FakeMap as Map,
	FakeMarker as Marker,
	FakeNavigationControl as NavigationControl,
	FakePopup as Popup,
}
