import { configure, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { menuItem, sale } from "@web/test-utils/kitchen-fixtures.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { HttpResponse, http } from "msw"
import { describe, expect, it, vi } from "vitest"
import { SaleForm } from "../sale-form.tsx"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

setupApiServer()

describe("SaleForm", () => {
	it("mengisi pendapatan dari harga dan mengirim penjualan", async () => {
		let sent: unknown = null
		apiServer.use(
			http.post("/api/sales", async ({ request }) => {
				sent = await request.json()
				return HttpResponse.json({ data: sale() }, { status: 201 })
			}),
		)
		const onClose = vi.fn()
		const user = userEvent.setup()
		renderInRouter(<SaleForm menu={[menuItem()]} onClose={onClose} />, createTestQueryClient())
		await user.click(await screen.findByRole("button", { name: /Pilih menu/ }))
		await user.click(screen.getByRole("option", { name: "Es Kopi Susu" }))
		await user.type(screen.getByRole("textbox", { name: "Jumlah terjual" }), "3")
		const revenue = screen.getByRole("textbox", { name: "Total pendapatan (Rp)" })
		expect(revenue).toHaveValue("66000")
		await user.clear(revenue)
		await user.type(revenue, "60000")
		await user.type(screen.getByRole("textbox", { name: "Jumlah terjual" }), "0")
		expect(revenue).toHaveValue("60000")
		await user.click(screen.getByRole("button", { name: "Simpan penjualan" }))
		await waitFor(() => expect(onClose).toHaveBeenCalled())
		expect(sent).toMatchObject({ menuItemId: "menu-1", quantity: 30, revenue: 60000 })
	})
})
