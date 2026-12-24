import { configure, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { problemResponse } from "@web/test-utils/api-handlers.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { menuItem, pageOf } from "@web/test-utils/kitchen-fixtures.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { resetSearch, searchNow } from "@web/test-utils/search-route-mock.ts"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { SaleFormDialog } from "../sale-form-dialog.tsx"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

vi.mock("@tanstack/react-router", async (original) => {
	const { withSearchRoute } = await import("@web/test-utils/search-route-mock.ts")
	return withSearchRoute(await original<object>())
})

setupApiServer()
beforeEach(() => resetSearch({ tab: "penjualan" }))

const open = () => renderInRouter(<SaleFormDialog onClose={vi.fn()} />, createTestQueryClient())

describe("SaleFormDialog", () => {
	it("menampilkan formulir saat menu ada", async () => {
		apiServer.use(http.get("/api/menu", () => HttpResponse.json(pageOf([menuItem()]))))
		open()
		expect(await screen.findByRole("button", { name: "Simpan penjualan" })).toBeInTheDocument()
	})

	it("mengarahkan ke tab Menu saat belum ada menu", async () => {
		apiServer.use(http.get("/api/menu", () => HttpResponse.json(pageOf([]))))
		open()
		await userEvent.click(await screen.findByRole("button", { name: "Buka tab Menu" }))
		expect(searchNow()).toEqual({ tab: "menu" })
	})

	it("menawarkan coba lagi saat gagal", async () => {
		apiServer.use(
			http.get("/api/menu", () => problemResponse({ status: 500, code: "INTERNAL_ERROR" })),
		)
		open()
		expect(await screen.findByRole("button", { name: "Coba lagi" })).toBeInTheDocument()
	})
})
