import { configure, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { useSaleDialog } from "@web/routes/_authenticated/app/produksi/_hooks/use-sale-dialog.ts"
import { useSalesImport } from "@web/routes/_authenticated/app/produksi/_hooks/use-sales-import.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { pageOf } from "@web/test-utils/kitchen-fixtures.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { resetSearch } from "@web/test-utils/search-route-mock.ts"
import { HttpResponse, http } from "msw"
import { describe, expect, it, vi } from "vitest"
import { SalesTab } from "../sales-tab.tsx"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

vi.mock("@tanstack/react-router", async (original) => {
	const { withSearchRoute } = await import("@web/test-utils/search-route-mock.ts")
	return withSearchRoute(await original<object>())
})

setupApiServer()

function Page() {
	return <SalesTab page={{ sale: useSaleDialog(), upload: useSalesImport() }} />
}

describe("SalesTab", () => {
	it("menyusun daftar, gerbang, impor, dan dialog tambah", async () => {
		resetSearch({ tab: "penjualan" })
		apiServer.use(
			http.get("/api/sales", () => HttpResponse.json(pageOf([]))),
			http.get("/api/menu", () => HttpResponse.json(pageOf([]))),
			http.get("/api/sales/duplicates", () => HttpResponse.json({ data: { count: 0, rows: [] } })),
		)
		renderInRouter(<Page />, createTestQueryClient())
		expect(await screen.findByText("Data penjualan bersih")).toBeInTheDocument()
		expect(screen.getByRole("button", { name: /Pilih file CSV/ })).toBeInTheDocument()
		await userEvent.click(screen.getByRole("button", { name: "Tambah penjualan" }))
		expect(await screen.findByRole("dialog", { name: "Tambah penjualan" })).toBeInTheDocument()
	})
})
