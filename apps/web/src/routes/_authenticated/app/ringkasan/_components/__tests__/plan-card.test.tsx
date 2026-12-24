import { screen } from "@testing-library/react"
import {
	mockHome,
	NO_SALES_PRIORITY,
} from "@web/routes/_authenticated/app/ringkasan/__tests__/home-fixtures.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockServerError } from "@web/test-utils/auth-server.ts"
import { renderPart } from "@web/test-utils/render-part.tsx"
import { describe, expect, it } from "vitest"
import { PlanCard } from "../plan-card.tsx"

setupApiServer()

describe("PlanCard", { timeout: 20_000 }, () => {
	it("menampilkan rencana sebagai wilayah berjudul", async () => {
		await renderPart(<PlanCard />, "Besok buat 118 porsi, 2 menu", { setup: () => mockHome() })
		expect(screen.getByRole("region", { name: "Besok buat 118 porsi, 2 menu" })).toBeVisible()
		expect(screen.getAllByRole("listitem")).toHaveLength(2)
	})

	it("menuntun mengisi penjualan dulu", async () => {
		await renderPart(<PlanCard />, "Masukkan penjualan pertamamu", {
			setup: () => mockHome({ priority: NO_SALES_PRIORITY }),
		})
		expect(screen.getByRole("link", { name: "Masukkan penjualan" })).toHaveAttribute(
			"href",
			"/app/produksi?tab=penjualan",
		)
		expect(screen.queryByRole("button", { name: "Pakai rencana" })).toBeNull()
	})

	it("menampilkan kegagalan tanpa teks server", async () => {
		await renderPart(<PlanCard />, "Rencana besok belum bisa dimuat", {
			setup: () => {
				mockHome()
				mockServerError("get", "/api/production/priority")
			},
		})
		expect(screen.queryByText(/Rincian dari server/)).toBeNull()
	})
})
