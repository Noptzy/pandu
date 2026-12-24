import { screen, waitFor } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockServerError } from "@web/test-utils/auth-server.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { describe, expect, it } from "vitest"
import { AreaShapes } from "../area-shapes.tsx"
import { SAMPLE_AREA_COUNT } from "./shape-fixtures.ts"

setupApiServer()

async function mount(focusId: number | null = null) {
	renderInRouter(
		<AreaShapes label="Peta skor" mode="kopi" ranks={3} focusId={focusId} />,
		createTestQueryClient(),
	)
	return screen.findByRole("img", { name: "Peta skor" })
}

describe("AreaShapes", () => {
	it("menggambar tiap wilayah berwarna beserta peringkatnya", async () => {
		const map = await mount()
		await waitFor(() => expect(map.querySelectorAll("[data-area]")).toHaveLength(SAMPLE_AREA_COUNT))
		await waitFor(() => expect(map.querySelectorAll("circle").length).toBeGreaterThan(0))
		expect(map.querySelector("[data-area='15']")).toHaveClass("fill-score-4")
	})

	it("menebalkan garis wilayah yang disorot", async () => {
		const map = await mount(15)
		await waitFor(() => expect(map.querySelector("[data-focus-area='15']")).not.toBeNull())
	})

	it("tetap menggambar wilayah tanpa warna saat skor gagal dimuat", async () => {
		mockServerError("get", "/api/areas")
		const map = await mount()
		await waitFor(() => expect(map.querySelectorAll("[data-area]")).toHaveLength(SAMPLE_AREA_COUNT))
		expect(map.querySelector("[data-area]")).toHaveClass("fill-surface-3")
	})

	it("tetap berlabel saat peta wilayah gagal dimuat", async () => {
		mockServerError("get", "/api/map/areas")
		const map = await mount()
		expect(map).toHaveAttribute("viewBox")
		expect(map.querySelectorAll("[data-area]")).toHaveLength(0)
	})
})
