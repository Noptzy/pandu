import { configure, screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockSession, recordBodies } from "@web/test-utils/auth-server"
import { renderAt } from "@web/test-utils/render-app"
import { HttpResponse, http } from "msw"
import { beforeAll, beforeEach, describe, expect, it } from "vitest"
import {
	mockPriority,
	mockWeights,
	PLAN_APPROVAL,
} from "../produksi/__tests__/priority-fixtures.ts"

setupApiServer()

const PLAN = {
	...PLAN_APPROVAL,
	details: [
		{ label: "Menu dibuat", value: "2 menu" },
		{ label: "Es Kopi Susu", value: "40 gelas" },
		{ label: "Rice Bowl Ayam", value: "31 porsi" },
	],
}

describe("halaman Produksi", { timeout: 60_000 }, () => {
	beforeAll(() => {
		configure({ asyncUtilTimeout: 15_000 })
	})

	beforeEach(() => {
		mockSession(ONBOARDED_SESSION)
		mockPriority()
		mockWeights()
	})

	it("menampilkan judul, empat tab, dan prioritas besok", async () => {
		renderAt("/app/produksi")
		expect(await screen.findByRole("heading", { level: 1, name: "Produksi" })).toBeInTheDocument()
		const tabs = within(await screen.findByRole("tablist", { name: "Bagian produksi" }))
		expect(tabs.getAllByRole("tab").map((tab) => tab.textContent)).toEqual([
			"Prioritas besok",
			"Menu",
			"Penjualan",
			"Bobot",
		])
		expect(await screen.findByRole("button", { name: "Hitungan Es Kopi Susu" })).toBeInTheDocument()
		expect(screen.getByText("Jumat, 25 Desember: 71 porsi")).toBeInTheDocument()
	})

	it("pindah ke tab Bobot lewat alamat dan menyembunyikan persetujuan", async () => {
		const router = renderAt("/app/produksi")
		const user = userEvent.setup()
		await user.click(await screen.findByRole("tab", { name: "Bobot" }))
		await waitFor(() => expect(router.state.location.search).toEqual({ tab: "bobot" }))
		expect(await screen.findByText("Urutan dengan bobot ini")).toBeInTheDocument()
		expect(screen.queryByRole("button", { name: "Setujui rencana" })).toBeNull()
	})

	it("menyimpan rencana hanya setelah pemilik menekan Pakai rencana di dialog", async () => {
		const requested = recordBodies("post", "/api/production/plan", () =>
			HttpResponse.json({ data: PLAN }, { status: 201 }),
		)
		const approved = recordBodies("post", "/api/approvals/:id/approve", () =>
			HttpResponse.json({ data: { ...PLAN, status: "approved" } }),
		)
		apiServer.use(http.get("/api/approvals", () => HttpResponse.json({ data: [] })))
		renderAt("/app/produksi")
		const user = userEvent.setup()
		await screen.findByRole("button", { name: "Hitungan Es Kopi Susu" })
		await user.click(screen.getByRole("button", { name: "Pakai rencana" }))
		const dialog = within(await screen.findByRole("dialog"))
		expect(requested.bodies).toHaveLength(0)
		await user.click(dialog.getByRole("button", { name: "Pakai rencana" }))
		await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull())
		expect(approved.bodies).toHaveLength(1)
		expect(await screen.findByText("Rencana besok dipakai")).toBeInTheDocument()
	})
})
