import { screen, waitFor, within } from "@testing-library/react"
import {
	mockPriority,
	mockWeights,
} from "@web/routes/_authenticated/app/produksi/__tests__/priority-fixtures.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { mockServerError } from "@web/test-utils/auth-server"
import { renderPart } from "@web/test-utils/render-part"
import { describe, expect, it } from "vitest"
import { WeightsTab } from "../weights-tab.tsx"

setupApiServer()

describe("WeightsTab", { timeout: 20_000 }, () => {
	it("menampilkan enam geseran dan urutan yang ikut berubah", async () => {
		const { user } = await renderPart(<WeightsTab />, "Urutan dengan bobot ini", {
			setup: () => {
				mockPriority()
				mockWeights()
			},
		})
		expect(screen.getAllByRole("slider")).toHaveLength(6)
		const list = await screen.findByRole("list", { name: "Urutan menu" })
		expect(within(list).getAllByRole("listitem")).toHaveLength(3)
		await user.click(screen.getByRole("radio", { name: "Fokus efisiensi modal" }))
		expect(screen.getByRole("slider", { name: "Perputaran stok" })).toHaveValue("25")
		expect(screen.getByText("Perubahan belum disimpan")).toBeInTheDocument()
		expect(screen.getByText("Total 100")).toBeInTheDocument()
	})

	it("menawarkan coba lagi saat bobot gagal dimuat", async () => {
		const { user } = await renderPart(<WeightsTab />, "Bobot belum bisa dimuat", {
			setup: () => {
				mockPriority()
				mockServerError("get", "/api/production/weights")
			},
		})
		mockWeights()
		await user.click(screen.getByRole("button", { name: "Coba lagi" }))
		await waitFor(() => expect(screen.getAllByRole("slider")).toHaveLength(6))
	})
})
