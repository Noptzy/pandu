import { render } from "@testing-library/react"
import type { ReactElement } from "react"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"
import { LAYER_ID } from "../map-layers.ts"
import type { AreaMapProps } from "../map-types.ts"
import { useAreaMap } from "../use-area-map.ts"
import { FakeMarker, lastMap, resetFakes } from "./fake-maplibre.ts"
import { areas, fnb, metrics, options, pullers } from "./map-fixtures.ts"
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

describe("sinkronisasi properti", () => {
	it("menambah lapisan sekali saat gaya termuat", async () => {
		await mount(<Harness {...props()} />)
		lastMap().loadStyle()
		lastMap().loadStyle()
		expect(lastMap().addLayer).toHaveBeenCalledTimes(8)
	})

	it("mengganti warna isian dan penanda saat mode berubah", async () => {
		const view = await mount(<Harness {...props()} />)
		lastMap().loadStyle()
		view.rerender(<Harness {...props({ mode: "makan" })} />)
		expect(lastMap().setPaintProperty).toHaveBeenCalledWith(
			LAYER_ID.fill,
			"fill-color",
			expect.anything(),
		)
		expect(FakeMarker.instances.at(-5)?.element.getAttribute("aria-label")).toBe(
			"Area 6, peringkat 1",
		)
	})

	it("memperbarui filter saat lapisan diubah", async () => {
		const view = await mount(<Harness {...props({ layers: { kafe: true } })} />)
		lastMap().loadStyle()
		view.rerender(<Harness {...props({ layers: { kafe: false } })} />)
		expect(lastMap().setFilter).toHaveBeenCalledWith(LAYER_ID.fnb, expect.anything())
		expect(lastMap().setFilter).toHaveBeenCalledWith(LAYER_ID.pullers, expect.anything())
	})

	it("tidak mengubah filter bila lapisan tidak diberikan", async () => {
		const view = await mount(<Harness {...props()} />)
		lastMap().loadStyle()
		view.rerender(<Harness {...props({ mode: "makan" })} />)
		expect(lastMap().setFilter).not.toHaveBeenCalled()
	})

	it("memperbarui sumber saat data berubah dan membiarkannya saat sama", async () => {
		const view = await mount(<Harness {...props()} />)
		lastMap().loadStyle()
		view.rerender(<Harness {...props({ mode: "kopi" })} />)
		expect(lastMap().sources.get("areas")?.setData).not.toHaveBeenCalled()
		const nextMetrics = { ...metrics, kopi: { ...metrics.kopi } }
		view.rerender(<Harness {...props({ areas, metrics: nextMetrics, fnb, pullers })} />)
		expect(lastMap().sources.get("areas")?.setData).toHaveBeenCalledTimes(1)
	})
})
