import { screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { problemResponse } from "@web/test-utils/api-handlers"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION, ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import {
	mockNetworkFailure,
	mockServerError,
	mockSession,
	recordBodies,
} from "@web/test-utils/auth-server"
import { renderAt } from "@web/test-utils/render-app"
import { delay, HttpResponse, http } from "msw"
import { describe, expect, it, vi } from "vitest"

vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

setupApiServer()

const LOAD_MS = 15000

describe("penjaga rute _authenticated", { timeout: 30000 }, () => {
	it.each(["/app/chat", "/app/peta", "/app/produksi", "/app/chat", "/app/pengaturan", "/sambutan"])(
		"mengarahkan pengunjung yang belum masuk dari %s ke /masuk dan mengingat halamannya",
		async (path) => {
			mockSession(null)
			const router = renderAt(path)
			await waitFor(() => expect(router.state.location.pathname).toBe("/masuk"), {
				timeout: LOAD_MS,
			})
			expect(router.state.location.search).toEqual({ redirect: path })
		},
	)

	it("mengingat parameter pencarian saat mengarahkan ke /masuk", async () => {
		mockSession(null)
		const router = renderAt("/app/peta?tanya=kopi%20susu")
		await waitFor(() => expect(router.state.location.pathname).toBe("/masuk"), { timeout: LOAD_MS })
		expect(router.state.location.search).toEqual({ redirect: "/app/peta?tanya=kopi+susu" })
	})

	it("mengarahkan pengguna baru yang membuka dashboard ke /sambutan", async () => {
		mockSession(FRESH_SESSION)
		const router = renderAt("/app/chat")
		await waitFor(() => expect(router.state.location.pathname).toBe("/sambutan"), {
			timeout: LOAD_MS,
		})
	})

	it("mengarahkan pengguna baru yang membuka /app ke /sambutan", async () => {
		mockSession(FRESH_SESSION)
		const router = renderAt("/app")
		await waitFor(() => expect(router.state.location.pathname).toBe("/sambutan"), {
			timeout: LOAD_MS,
		})
	})

	it("membiarkan pengguna baru tetap di /sambutan dan di /sambutan/", async () => {
		mockSession(FRESH_SESSION)
		const router = renderAt("/sambutan")
		await screen.findByRole("heading", { level: 1 }, { timeout: LOAD_MS })
		expect(router.state.location.pathname).toBe("/sambutan")
	})

	it("mengarahkan pengguna yang sudah selesai sambutan dari /sambutan ke dashboard", async () => {
		mockSession(ONBOARDED_SESSION)
		const router = renderAt("/sambutan")
		await waitFor(() => expect(router.state.location.pathname).toBe("/app/chat"), {
			timeout: LOAD_MS,
		})
	})

	it("membuka /app sebagai /app/chat untuk pengguna yang sudah selesai sambutan", async () => {
		mockSession(ONBOARDED_SESSION)
		const router = renderAt("/app")
		await waitFor(() => expect(router.state.location.pathname).toBe("/app/chat"), {
			timeout: LOAD_MS,
		})
	})

	it("menampilkan halaman galat, bukan halaman masuk, saat server sesi gagal", async () => {
		mockServerError("get", "/api/auth/me")
		const router = renderAt("/app/chat")
		expect(
			await screen.findByRole(
				"heading",
				{ level: 1, name: "Ada yang salah di sistem kami" },
				{ timeout: LOAD_MS },
			),
		).toBeInTheDocument()
		expect(router.state.location.pathname).toBe("/app/chat")
	})

	it("menampilkan halaman galat saat jaringan putus dan tidak mengaku sudah keluar", async () => {
		mockNetworkFailure("get", "/api/auth/me")
		const router = renderAt("/app/produksi")
		expect(
			await screen.findByRole(
				"heading",
				{ level: 1, name: "Ada yang salah di sistem kami" },
				{ timeout: LOAD_MS },
			),
		).toBeInTheDocument()
		expect(router.state.location.pathname).toBe("/app/produksi")
		expect(document.body).not.toHaveTextContent("detail")
	})

	it("menampilkan halaman galat sekitar lima detik, bukan menunggu berpuluh detik, saat server sesi menggantung", async () => {
		apiServer.use(http.get("/api/auth/me", () => delay("infinite")))
		const started = Date.now()
		const router = renderAt("/app/chat")
		expect(
			await screen.findByRole(
				"heading",
				{ level: 1, name: "Ada yang salah di sistem kami" },
				{ timeout: LOAD_MS },
			),
		).toBeInTheDocument()
		expect(Date.now() - started).toBeLessThan(9000)
		expect(router.state.location.pathname).toBe("/app/chat")
	})
})

describe("tanda aktivitas di halaman terautentikasi", { timeout: 30_000 }, () => {
	it("memperpanjang sesi saat pengguna menyentuh halaman, bukan sebelumnya", async () => {
		mockSession(ONBOARDED_SESSION)
		const seen = recordBodies(
			"post",
			"/api/auth/activity",
			() => new HttpResponse(null, { status: 204 }),
		)
		const user = userEvent.setup()
		renderAt("/app/chat")
		const main = await screen.findByRole("main", {}, { timeout: 15_000 })
		expect(seen.bodies).toHaveLength(0)
		await user.click(main)
		await waitFor(() => expect(seen.bodies).toHaveLength(1))
	})

	it("mengalihkan ke /masuk saat server menjawab sesi sudah habis", async () => {
		mockSession(ONBOARDED_SESSION)
		apiServer.use(
			http.post("/api/auth/activity", () => problemResponse({ status: 401, code: "UNAUTHORIZED" })),
		)
		const user = userEvent.setup()
		const router = renderAt("/app/chat")
		await user.click(await screen.findByRole("main", {}, { timeout: 15_000 }))
		await waitFor(() => expect(router.state.location.pathname).toBe("/masuk"))
		expect(await screen.findByText("Sesi kamu sudah habis")).toBeInTheDocument()
	})
})
