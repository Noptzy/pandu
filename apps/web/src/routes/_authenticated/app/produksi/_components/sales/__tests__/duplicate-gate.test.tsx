import { configure, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { problemResponse } from "@web/test-utils/api-handlers.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { REMOVAL_APPROVAL, sale } from "@web/test-utils/kitchen-fixtures.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { HttpResponse, http } from "msw"
import { describe, expect, it, vi } from "vitest"
import { DuplicateGate } from "../duplicate-gate.tsx"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

setupApiServer()

const duplicates = (count: number) =>
	http.get("/api/sales/duplicates", () =>
		HttpResponse.json({ data: { count, rows: count ? [sale()] : [] } }),
	)

const open = () => renderInRouter(<DuplicateGate />, createTestQueryClient())

describe("DuplicateGate", () => {
	it("menghapus hanya setelah pemilik menekan tombolnya", async () => {
		let status = "none"
		apiServer.use(
			http.get("/api/sales/duplicates", () =>
				HttpResponse.json({
					data: { count: status === "approved" ? 0 : 2, rows: [sale()] },
				}),
			),
			http.get("/api/approvals", () =>
				HttpResponse.json({ data: status === "pending" ? [REMOVAL_APPROVAL] : [] }),
			),
			http.post("/api/sales/duplicates/removal-request", () => {
				status = "pending"
				return HttpResponse.json({ data: REMOVAL_APPROVAL }, { status: 201 })
			}),
			http.post("/api/approvals/:id/approve", () => {
				status = "approved"
				return HttpResponse.json({ data: { ...REMOVAL_APPROVAL, status: "approved" } })
			}),
		)
		const user = userEvent.setup()
		open()
		const button = await screen.findByRole("button", { name: "Hapus baris ganda" })
		expect(status).toBe("none")
		await user.click(button)
		expect(await screen.findByText("Data penjualan bersih")).toBeInTheDocument()
	})

	it("menyebut data bersih", async () => {
		apiServer.use(duplicates(0))
		open()
		expect(await screen.findByText("Data penjualan bersih")).toBeInTheDocument()
	})

	it("menawarkan coba lagi saat gagal", async () => {
		apiServer.use(
			http.get("/api/sales/duplicates", () =>
				problemResponse({ status: 500, code: "INTERNAL_ERROR" }),
			),
		)
		open()
		expect(await screen.findByRole("button", { name: "Coba lagi" })).toBeInTheDocument()
	})
})
