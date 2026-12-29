import { screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockServerError } from "@web/test-utils/auth-server.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { beforeEach, describe, expect, it } from "vitest"
import { Hero } from "../hero.tsx"
import { landingActions, landingStore } from "../landing-store.ts"
import { STRIP_COPY } from "../score-strip-view.ts"

setupApiServer()

beforeEach(() => landingActions.reset())

async function mount() {
	renderInRouter(<Hero />, createTestQueryClient())
	await screen.findByRole("heading", { level: 1 })
	return userEvent.setup()
}

describe("Hero", () => {
	it("menampilkan satu judul utama dan dua ajakan", async () => {
		await mount()
		expect(screen.getByRole("heading", { level: 1 })).toHaveTextContent(
			"Sebelum bayar sewa, cek dulu skor kecamatanmu",
		)
		expect(screen.getByRole("link", { name: "Cek skor kecamatan" })).toHaveAttribute(
			"href",
			"/peta",
		)
		expect(screen.getByRole("link", { name: "Daftar gratis" })).toHaveAttribute("href", "/daftar")
	})

	it("menampilkan skor kecamatan dari server beserta faktornya", async () => {
		await mount()
		expect(await screen.findByRole("heading", { level: 2, name: "Kiaracondong" })).toBeVisible()
		expect(document.querySelectorAll("#skor li").length).toBeGreaterThan(0)
	})

	it("mengganti kecamatan lewat peta dan profil lewat pilihan", async () => {
		const user = await mount()
		const [first] = await screen.findAllByRole("radio", { name: /skor/ })
		await user.click(first as HTMLElement)
		expect(landingStore.get().areaId).toBe(Number(first?.getAttribute("data-area")))
		await user.click(screen.getByRole("radio", { name: "Warung makan" }))
		expect(landingStore.get().profile).toBe("makan")
	})

	it("memilih kecamatan dari kartu peringkat teratas", async () => {
		const user = await mount()
		const card = screen.getByRole("heading", { name: "Peringkat teratas" })
			.parentElement as HTMLElement
		const [top] = await within(card).findAllByRole("button")
		await user.click(top as HTMLElement)
		expect(top).toHaveAttribute("aria-pressed", "true")
		expect(landingStore.get().areaId).not.toBeNull()
	})

	it("tetap menawarkan peta saat skor gagal dimuat", async () => {
		mockServerError("get", "/api/areas")
		await mount()
		await waitFor(() => expect(screen.getByText(STRIP_COPY.failed)).toBeVisible())
		expect(screen.getByRole("link", { name: "Cek skor kecamatan" })).toBeVisible()
	})
})
