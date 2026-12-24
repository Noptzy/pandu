import { screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { APPROVAL_COPY } from "@web/components/features/approval/approval-copy.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockServerError, mockSession } from "@web/test-utils/auth-server"
import { renderAt } from "@web/test-utils/render-app"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it } from "vitest"
import { APPROVAL, EMPTY_PRIORITY, mockHome } from "../ringkasan/__tests__/home-fixtures.ts"

setupApiServer()

const WAIT = { timeout: 15_000 }

async function openHome() {
	renderAt("/app/ringkasan")
	await screen.findByRole("heading", { level: 2, name: "Kopi Senja" }, WAIT)
	return within(screen.getByRole("main"))
}

describe("halaman Ringkasan", { timeout: 30_000 }, () => {
	beforeEach(() => mockSession(ONBOARDED_SESSION))

	it("menampilkan rencana besok, izin yang menunggu, dan area incaran", async () => {
		mockHome({ pending: [APPROVAL] })
		const main = await openHome()
		expect(await main.findByRole("button", { name: "Pakai rencana" }, WAIT)).toBeEnabled()
		expect(await main.findByRole("region", { name: APPROVAL_COPY.group })).toBeVisible()
		expect(await main.findByRole("heading", { level: 3, name: /incaran|Lokasimu/ })).toBeVisible()
	})

	it("menyimpan dari Ringkasan lalu mengganti tombolnya dengan hasil", async () => {
		const user = userEvent.setup()
		mockHome({ pending: [APPROVAL] })
		const main = await openHome()
		const card = within(await main.findByRole("region", { name: APPROVAL_COPY.group }))
		apiServer.use(
			http.post("/api/approvals/:id/approve", () =>
				HttpResponse.json({ data: { ...APPROVAL, status: "approved" } }),
			),
		)
		const [, accept] = card.getAllByRole("button")
		if (!accept) throw new Error("tombol izin tidak ada")
		await user.click(accept)
		await waitFor(() =>
			expect(main.queryByRole("region", { name: APPROVAL_COPY.group })).toBeNull(),
		)
	})

	it("memberi langkah awal saat akun masih kosong", async () => {
		mockHome({ priority: EMPTY_PRIORITY })
		const main = await openHome()
		expect(await main.findByText("Tambahkan menu pertamamu", undefined, WAIT)).toBeVisible()
		expect(main.getByRole("link", { name: "Tambah menu" })).toHaveAttribute(
			"href",
			"/app/produksi?tab=menu",
		)
	})

	it("menawarkan coba lagi tanpa teks mentah dari server", async () => {
		mockHome()
		mockServerError("get", "/api/production/priority")
		const main = await openHome()
		expect(await main.findByRole("alert", undefined, WAIT)).toHaveTextContent(
			"Rencana besok belum bisa dimuat",
		)
		expect(main.getByRole("button", { name: "Coba lagi" })).toBeEnabled()
		expect(main.queryByText(/Rincian dari server/)).toBeNull()
	})
})
