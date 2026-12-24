import { act, render } from "@testing-library/react"
import { type ReactElement, StrictMode } from "react"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { LAYER_ID } from "../map-layers.ts"
import { STYLE_URLS } from "../map-styles.ts"
import type { AreaMapProps } from "../map-types.ts"
import { useAreaMap } from "../use-area-map.ts"
import { FakeMap, FakeMarker, lastMap, resetFakes } from "./fake-maplibre.ts"
import { options } from "./map-fixtures.ts"
import { settleImport } from "./settle-import.ts"

vi.mock("maplibre-gl", async () => await import("./fake-maplibre.ts"))

const root = document.documentElement

function Harness(props: AreaMapProps) {
	const view = useAreaMap(props)
	return <div ref={view.containerRef} data-testid="peta" />
}

function props(overrides: Partial<AreaMapProps> = {}): AreaMapProps {
	return { ...options(), ...overrides }
}

async function mount(node: ReactElement) {
	const view = render(node)
	await settleImport()
	return view
}

beforeEach(() => {
	resetFakes()
	vi.useFakeTimers()
	root.classList.remove("dark")
})

afterEach(() => {
	root.classList.remove("dark")
	vi.useRealTimers()
})

describe("siklus hidup", () => {
	it("membuat peta di kontainer dan memberikan controller lewat onReady", async () => {
		const onReady = vi.fn()
		const view = await mount(<Harness {...props({ onReady })} />)
		expect(FakeMap.instances).toHaveLength(1)
		expect(lastMap().options.container).toBe(view.getByTestId("peta"))
		expect(onReady).toHaveBeenCalledTimes(1)
		expect(onReady.mock.calls[0]?.[0].map).toBe(lastMap())
	})

	it("memuat modul peta dengan import malas, bukan saat render pertama", () => {
		render(<Harness {...props()} />)
		expect(FakeMap.instances).toHaveLength(0)
	})

	it("menghancurkan peta saat komponen dilepas", async () => {
		const view = await mount(<Harness {...props()} />)
		const map = lastMap()
		view.unmount()
		expect(map.remove).toHaveBeenCalledTimes(1)
	})

	it("tidak membuat peta bila komponen sudah dilepas sebelum modul datang", async () => {
		const onReady = vi.fn()
		const view = render(<Harness {...props({ onReady })} />)
		view.unmount()
		await settleImport()
		expect(FakeMap.instances).toHaveLength(0)
		expect(onReady).not.toHaveBeenCalled()
	})

	it("tidak membuat peta ulang saat properti berubah", async () => {
		const view = await mount(<Harness {...props()} />)
		view.rerender(<Harness {...props({ mode: "makan", zoom: 14 })} />)
		expect(FakeMap.instances).toHaveLength(1)
		expect(lastMap().remove).not.toHaveBeenCalled()
	})

	it("memakai mode dan lapisan terbaru bila properti berubah sebelum modul datang", async () => {
		const view = render(<Harness {...props({ mode: "kopi", layers: { kafe: true } })} />)
		view.rerender(<Harness {...props({ mode: "makan", layers: { kafe: false } })} />)
		await settleImport()
		lastMap().loadStyle()
		const paint = (lastMap().layers.get(LAYER_ID.fill) as { paint: Record<string, unknown> }).paint
		expect(JSON.stringify(paint["fill-color"])).toContain('"makan"')
	})

	it("menyisakan satu peta hidup di StrictMode", async () => {
		await mount(
			<StrictMode>
				<Harness {...props()} />
			</StrictMode>,
		)
		const alive = FakeMap.instances.filter((map) => map.remove.mock.calls.length === 0)
		expect(alive).toHaveLength(1)
	})
})

describe("penangan kejadian", () => {
	it("memakai penangan terbaru tanpa membuat peta ulang", async () => {
		const first = vi.fn()
		const second = vi.fn()
		const view = await mount(<Harness {...props({ onSelect: first })} />)
		view.rerender(<Harness {...props({ onSelect: second })} />)
		FakeMarker.instances[0]?.element.click()
		expect(first).not.toHaveBeenCalled()
		expect(second).toHaveBeenCalledWith(0)
	})

	it("meneruskan hover dari peta", async () => {
		const onHover = vi.fn()
		await mount(<Harness {...props({ onHover })} />)
		lastMap().loadStyle()
		lastMap().emit(`mousemove:${LAYER_ID.fill}`, {
			features: [{ properties: { id: 3 } }],
			point: {},
			lngLat: {},
		})
		expect(onHover).toHaveBeenCalledWith(3)
	})

	it("tidak gagal bila penangan tidak diberikan", async () => {
		await mount(<Harness {...props()} />)
		lastMap().loadStyle()
		expect(() => {
			lastMap().emit(`click:${LAYER_ID.fill}`, { features: [{ properties: { id: 3 } }] })
			lastMap().emit(`mouseleave:${LAYER_ID.fill}`)
			FakeMarker.instances[0]?.element.click()
			vi.advanceTimersByTime(7000)
		}).not.toThrow()
	})
})

describe("ketahanan", () => {
	it("beralih ke gaya cadangan setelah 7 detik dan memanggil onFallback", async () => {
		const onFallback = vi.fn()
		await mount(<Harness {...props({ onFallback })} />)
		act(() => {
			vi.advanceTimersByTime(7000)
		})
		expect(lastMap().setStyle).toHaveBeenCalledWith(expect.objectContaining({ version: 8 }), {
			diff: false,
		})
		expect(onFallback).toHaveBeenCalledTimes(1)
	})

	it("mengganti gaya saat kelas dark pada html berubah", async () => {
		await mount(<Harness {...props()} />)
		lastMap().loadStyle()
		await act(async () => {
			root.classList.add("dark")
			await vi.advanceTimersByTimeAsync(0)
		})
		expect(lastMap().setStyle).toHaveBeenCalledWith(STYLE_URLS.dark, { diff: false })
	})

	it("terbang ke area lewat controller dengan padding", async () => {
		const onReady = vi.fn()
		await mount(<Harness {...props({ onReady })} />)
		onReady.mock.calls[0]?.[0].select(2, { fly: true, padding: 70 })
		expect(lastMap().fitBounds).toHaveBeenCalledWith(
			[
				[111, -7],
				[112, -6],
			],
			{ padding: 70, maxZoom: 14, duration: 800 },
		)
	})
})
