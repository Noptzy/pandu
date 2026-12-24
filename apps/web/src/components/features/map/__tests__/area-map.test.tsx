import { render, screen } from "@testing-library/react"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { AreaMap } from "../area-map.tsx"
import { FakeMap, lastMap, resetFakes } from "./fake-maplibre.ts"
import { options } from "./map-fixtures.ts"
import { settleImport } from "./settle-import.ts"

vi.mock("maplibre-gl", async () => await import("./fake-maplibre.ts"))

beforeEach(resetFakes)

describe("AreaMap", () => {
	it("menampilkan wilayah peta dengan nama yang bisa dibaca pembaca layar", () => {
		render(<AreaMap {...options()} />)
		expect(screen.getByRole("region", { name: "Peta kecamatan" })).toBeInTheDocument()
	})

	it("memenuhi induknya dan menggabungkan className tambahan", () => {
		render(<AreaMap {...options()} className="rounded-lg" />)
		const region = screen.getByRole("region", { name: "Peta kecamatan" })
		expect(region).toHaveClass("size-full", "rounded-lg")
	})

	it("memasang peta di elemen yang dirender setelah modul peta datang", async () => {
		render(<AreaMap {...options()} />)
		await settleImport()
		expect(lastMap().options.container).toBe(screen.getByRole("region", { name: "Peta kecamatan" }))
	})

	it("memberikan controller lewat onReady", async () => {
		const onReady = vi.fn()
		render(<AreaMap {...options()} onReady={onReady} />)
		await settleImport()
		expect(onReady).toHaveBeenCalledWith(expect.objectContaining({ map: lastMap() }))
	})

	it("menghancurkan peta saat dilepas", async () => {
		const view = render(<AreaMap {...options()} />)
		await settleImport()
		view.unmount()
		expect(FakeMap.instances.every((map) => map.remove.mock.calls.length === 1)).toBe(true)
	})
})
