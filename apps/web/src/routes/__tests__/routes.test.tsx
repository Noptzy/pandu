import { screen } from "@testing-library/react"
import { RESET_PROBLEMS } from "@web/routes/_public/atur-ulang-kata-sandi/_constants/reset-copy.ts"
import { setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION, ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockSession } from "@web/test-utils/auth-server"
import { renderAt } from "@web/test-utils/render-app"
import { beforeEach, describe, expect, it, vi } from "vitest"

vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

setupApiServer()

const COLD_ROUTE_LOAD_MS = 5000

const pages = [
	["/", "Sebelum sewa tempat, cek dulu peta F&B Bandung"],
	["/peta", "Peta F&B Kota Bandung"],
	["/masuk", "Masuk ke PANDU"],
	["/daftar", "Buat akun PANDU"],
	["/lupa-kata-sandi", "Lupa kata sandi"],
	["/atur-ulang-kata-sandi", RESET_PROBLEMS.missing.title],
	["/app/ringkasan", "Ringkasan"],
	["/app/produksi", "Produksi"],
	["/app/chat", "Chat"],
	["/app/pengaturan", "Pengaturan"],
	["/app/peta", "Peta"],
] as const

describe("rute", () => {
	beforeEach(() => {
		mockSession(ONBOARDED_SESSION)
	})

	it.each(pages)(
		"%s menampilkan judul %s",
		async (url, heading) => {
			mockSession(url.startsWith("/app") ? ONBOARDED_SESSION : null)
			renderAt(url)

			expect(
				await screen.findByRole(
					"heading",
					{ level: 1, name: heading },
					{ timeout: COLD_ROUTE_LOAD_MS },
				),
			).toBeInTheDocument()
		},
		COLD_ROUTE_LOAD_MS * 2,
	)

	it("membuka halaman dengan parameter pencarian yang tidak dikenal", async () => {
		renderAt("/peta?tanya=kopi%20susu")

		expect(
			await screen.findByRole("heading", { level: 1, name: "Peta F&B Kota Bandung" }),
		).toBeInTheDocument()
	})

	it("membuka halaman sambutan untuk pengguna baru", async () => {
		mockSession(FRESH_SESSION)
		renderAt("/sambutan")

		expect(
			await screen.findByRole("heading", { level: 1, name: "Usahamu sekarang di tahap mana?" }),
		).toBeInTheDocument()
	})

	it("mengarahkan /app ke /app/chat", async () => {
		const router = renderAt("/app")

		expect(await screen.findByRole("heading", { level: 1, name: "Chat" })).toBeInTheDocument()
		expect(router.state.location.pathname).toBe("/app/chat")
	})

	it("tetap membuka halaman walau alamat berakhiran garis miring", async () => {
		mockSession(null)
		renderAt("/masuk/")

		expect(
			await screen.findByRole("heading", { level: 1, name: "Masuk ke PANDU" }),
		).toBeInTheDocument()
	})

	it("tidak menampilkan halaman publik di bawah /app", async () => {
		renderAt("/app/masuk")

		expect(await screen.findByRole("heading", { level: 1, name: /tidak ditemukan/ })).toBeVisible()
	})
})
