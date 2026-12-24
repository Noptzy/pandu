import { screen } from "@testing-library/react"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { SAVED_BUSINESS } from "@web/test-utils/auth-fixtures"
import { mockServerError } from "@web/test-utils/auth-server"
import { renderPart } from "@web/test-utils/render-part"
import { delay, HttpResponse, http } from "msw"
import { describe, expect, it } from "vitest"
import { ProfileCard } from "../profile-card.tsx"

setupApiServer()

function mockBusiness(wait = 0) {
	apiServer.use(
		http.get("/api/business", async () => {
			await delay(wait)
			return HttpResponse.json({ data: SAVED_BUSINESS })
		}),
	)
}

describe("ProfileCard", { timeout: 20_000 }, () => {
	it("menunjukkan sedang memuat lalu isiannya", async () => {
		await renderPart(<ProfileCard />, "Memuat profil usaha…", { setup: () => mockBusiness(150) })
		expect(await screen.findByRole("textbox", { name: "Nama usaha" })).toHaveValue("Kopi Senja")
		expect(screen.queryByText("Memuat profil usaha…")).toBeNull()
	})

	it("menautkan ulang pertanyaan awal dengan penanda ulang", async () => {
		await renderPart(<ProfileCard />, "Ubah jawaban", { setup: () => mockBusiness() })
		expect(screen.getByRole("link", { name: "Ubah jawaban" })).toHaveAttribute(
			"href",
			"/sambutan?ulang=ya",
		)
	})

	it("menawarkan coba lagi saat gagal dimuat", async () => {
		const { user } = await renderPart(<ProfileCard />, "Profil usaha belum bisa dimuat.", {
			setup: () => mockServerError("get", "/api/business"),
		})
		mockBusiness()
		await user.click(screen.getByRole("button", { name: "Coba lagi" }))
		expect(await screen.findByRole("textbox", { name: "Nama usaha" })).toBeVisible()
	})
})
