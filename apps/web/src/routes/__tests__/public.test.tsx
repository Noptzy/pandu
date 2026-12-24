import { screen, waitFor } from "@testing-library/react"
import { RESET_PROBLEMS } from "@web/routes/_public/atur-ulang-kata-sandi/_constants/reset-copy.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION, ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockNetworkFailure, mockServerError, mockSession } from "@web/test-utils/auth-server"
import { renderAt } from "@web/test-utils/render-app"
import { delay, http } from "msw"
import { describe, expect, it, vi } from "vitest"

vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

setupApiServer()

const LOAD_MS = 15000

describe("penjaga rute _public", { timeout: 30000 }, () => {
	it.each(["/masuk", "/daftar"])("membiarkan pengunjung membuka %s", async (path) => {
		mockSession(null)
		const router = renderAt(path)
		await screen.findByRole("heading", { level: 1 }, { timeout: LOAD_MS })
		expect(router.state.location.pathname).toBe(path)
	})

	it.each(["/masuk", "/daftar"])(
		"mengarahkan pengguna yang sudah masuk dari %s ke dashboard",
		async (path) => {
			mockSession(ONBOARDED_SESSION)
			const router = renderAt(path)
			await waitFor(() => expect(router.state.location.pathname).toBe("/app/chat"), {
				timeout: LOAD_MS,
			})
		},
	)

	it.each(["/masuk", "/daftar"])(
		"mengarahkan pengguna baru yang sudah masuk dari %s ke /sambutan",
		async (path) => {
			mockSession(FRESH_SESSION)
			const router = renderAt(path)
			await waitFor(() => expect(router.state.location.pathname).toBe("/sambutan"), {
				timeout: LOAD_MS,
			})
		},
	)

	it("membawa pengguna yang sudah masuk ke halaman yang diminta lewat redirect", async () => {
		mockSession(ONBOARDED_SESSION)
		const router = renderAt("/masuk?redirect=%2Fapp%2Fproduksi")
		await waitFor(() => expect(router.state.location.pathname).toBe("/app/produksi"), {
			timeout: LOAD_MS,
		})
	})

	it.each([
		"//evil.com",
		"https://evil.com",
		"javascript:alert(1)",
		"/\\evil.com",
		"/%2F/evil.com",
	])("mengabaikan redirect jahat %s dan memakai dashboard", async (hostile) => {
		mockSession(ONBOARDED_SESSION)
		const router = renderAt(`/masuk?redirect=${encodeURIComponent(hostile)}`)
		await waitFor(() => expect(router.state.location.pathname).toBe("/app/chat"), {
			timeout: LOAD_MS,
		})
		expect(window.location.hostname).not.toContain("evil")
	})

	it("menghapus redirect jahat dari alamat halaman masuk untuk pengunjung", async () => {
		mockSession(null)
		const router = renderAt(`/masuk?redirect=${encodeURIComponent("//evil.com")}`)
		await screen.findByRole("heading", { level: 1 }, { timeout: LOAD_MS })
		expect(router.state.location.search).toEqual({})
	})

	it("tetap menampilkan halaman masuk saat pemeriksaan sesi gagal", async () => {
		mockServerError("get", "/api/auth/me")
		const router = renderAt("/masuk")
		await screen.findByRole("heading", { level: 1 }, { timeout: LOAD_MS })
		expect(router.state.location.pathname).toBe("/masuk")
	})

	it("tetap menampilkan halaman daftar saat jaringan putus", async () => {
		mockNetworkFailure("get", "/api/auth/me")
		renderAt("/daftar")
		expect(
			await screen.findByRole("heading", { level: 1 }, { timeout: LOAD_MS }),
		).toBeInTheDocument()
	})

	it("menampilkan penanda memuat lalu halaman masuk saat pemeriksaan sesi menggantung", async () => {
		apiServer.use(http.get("/api/auth/me", () => delay("infinite")))
		const router = renderAt("/masuk")
		expect(
			await screen.findByText("Sebentar, halamannya sedang disiapkan…", {}, { timeout: 4000 }),
		).toBeInTheDocument()
		expect(
			await screen.findByRole("heading", { level: 1, name: "Masuk ke PANDU" }, { timeout: 10000 }),
		).toBeInTheDocument()
		expect(router.state.location.pathname).toBe("/masuk")
	})

	it.each([
		["/lupa-kata-sandi", "Lupa kata sandi"],
		["/atur-ulang-kata-sandi", RESET_PROBLEMS.missing.title],
	])("memberi jalan kembali ke halaman masuk dari %s", async (path, title) => {
		mockSession(null)
		renderAt(path)
		expect(
			await screen.findByRole("heading", { level: 1, name: title }, { timeout: LOAD_MS }),
		).toBeInTheDocument()
		expect(screen.getByRole("link", { name: "Kembali ke halaman masuk" })).toHaveAttribute(
			"href",
			"/masuk",
		)
	})
})
