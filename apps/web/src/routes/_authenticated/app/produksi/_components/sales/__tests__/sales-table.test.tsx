import { configure, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { problemResponse } from "@web/test-utils/api-handlers.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { pageOf, sale } from "@web/test-utils/kitchen-fixtures.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { resetSearch } from "@web/test-utils/search-route-mock.ts"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { SalesTable } from "../sales-table.tsx"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

vi.mock("@tanstack/react-router", async (original) => {
	const { withSearchRoute } = await import("@web/test-utils/search-route-mock.ts")
	return withSearchRoute(await original<object>())
})

setupApiServer()
beforeEach(() => {
	resetSearch({ tab: "penjualan" })
	apiServer.use(
		http.get("/api/sales/duplicates", () =>
			HttpResponse.json({ data: { count: 1, rows: [sale({ id: "sale-2" })] } }),
		),
	)
})

const open = (onAdd = vi.fn()) =>
	renderInRouter(<SalesTable onAdd={onAdd} />, createTestQueryClient())

describe("SalesTable", () => {
	it("menampilkan baris dan catatan ganda", async () => {
		apiServer.use(
			http.get("/api/sales", () => HttpResponse.json(pageOf([sale(), sale({ id: "sale-2" })]))),
		)
		open()
		expect(await screen.findByText("Sama persis dengan penjualan lain")).toBeInTheDocument()
		expect(screen.getAllByRole("row")).toHaveLength(3)
	})

	it("menjelaskan daftar kosong dan tetap bisa menambah", async () => {
		apiServer.use(http.get("/api/sales", () => HttpResponse.json(pageOf([]))))
		const onAdd = vi.fn()
		open(onAdd)
		expect(await screen.findByText("Belum ada penjualan")).toBeInTheDocument()
		await userEvent.click(screen.getByRole("button", { name: "Catat penjualan pertama" }))
		expect(onAdd).toHaveBeenCalledOnce()
	})

	it("menawarkan coba lagi saat gagal", async () => {
		apiServer.use(
			http.get("/api/sales", () => problemResponse({ status: 500, code: "INTERNAL_ERROR" })),
		)
		open()
		expect(await screen.findByRole("button", { name: "Coba lagi" })).toBeInTheDocument()
	})
})
