import { screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { clearToasts } from "@web/components/ui"
import { resetWelcome } from "@web/routes/_authenticated/sambutan/_stores/welcome-store.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { ONBOARDED_SESSION, SAVED_BUSINESS } from "@web/test-utils/auth-fixtures"
import { mockSession, recordBodies } from "@web/test-utils/auth-server"
import { renderAt } from "@web/test-utils/render-app"
import { heading, next, recordSave } from "@web/test-utils/render-welcome"
import { mockThirtyAreas } from "@web/test-utils/sambutan-fixtures"
import { HttpResponse, http } from "msw"
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest"

vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

setupApiServer()
beforeEach(() => {
	resetWelcome()
	mockSession(ONBOARDED_SESSION)
	mockThirtyAreas()
	apiServer.use(http.get("/api/business", () => HttpResponse.json({ data: SAVED_BUSINESS })))
})
afterEach(clearToasts)

const LOAD = { timeout: 10_000 }

async function open() {
	const router = renderAt("/app/pengaturan")
	await screen.findByRole("textbox", { name: "Nama usaha" }, LOAD)
	return { router, user: userEvent.setup() }
}

describe("halaman /app/pengaturan", { timeout: 30_000 }, () => {
	it("menampilkan profil, akun, dan hapus usaha", async () => {
		await open()
		expect(screen.getByRole("heading", { level: 1, name: "Pengaturan" })).toBeVisible()
		expect(screen.getByRole("heading", { name: "Profil usaha" })).toBeVisible()
		expect(screen.getByRole("heading", { name: "Akun" })).toBeVisible()
		expect(screen.getByRole("heading", { name: "Hapus usaha" })).toBeVisible()
	})

	it("menghapus usaha, membersihkan sesi, lalu membuka halaman masuk", async () => {
		const seen = recordBodies("delete", "/api/business", () => {
			mockSession(null)
			return new HttpResponse(null, { status: 204 })
		})
		const { router, user } = await open()
		await user.click(screen.getByRole("button", { name: "Hapus usaha" }))
		await user.type(await screen.findByRole("textbox", { name: /Ketik Kopi Senja/ }), "Kopi Senja")
		await user.click(screen.getByRole("button", { name: "Hapus usaha" }))
		await waitFor(() => expect(router.state.location.pathname).toBe("/masuk"), LOAD)
		expect(router.state.location.search).toEqual({})
		expect(seen.bodies).toEqual([{ confirmName: "Kopi Senja" }])
		expect(await screen.findByText("Usaha dan akunmu sudah dihapus")).toBeVisible()
		expect(screen.queryByRole("dialog", { name: /Hapus Kopi Senja/ })).toBeNull()
	})

	it("membawa pengguna lama mengulang pertanyaan awal dan menyimpannya", async () => {
		const saved = recordSave()
		const { router, user } = await open()
		await user.click(screen.getByRole("link", { name: "Ubah jawaban" }))
		await heading(0)
		expect(router.state.location.href).toBe("/sambutan?ulang=ya")
		await user.click(screen.getByRole("radio", { name: /Baru mau buka/ }))
		await next(user)
		await heading(1)
		await user.click(screen.getByRole("radio", { name: "Roti dan kue" }))
		await next(user)
		await heading(2)
		await next(user, "Lihat hasil")
		await heading(3)
		await next(user, "Mulai pakai PANDU")
		await waitFor(() => expect(saved.bodies).toHaveLength(1), LOAD)
		expect(saved.bodies[0]).toMatchObject({ name: "Kopi Senja", stage: "baru", fnbType: "roti" })
		await waitFor(() => expect(router.state.location.pathname).toBe("/app/chat"), LOAD)
	})

	it("kembali ke Pengaturan tanpa menyimpan saat dibatalkan", async () => {
		const saved = recordSave()
		const { router, user } = await open()
		await user.click(screen.getByRole("link", { name: "Ubah jawaban" }))
		await heading(0)
		await user.click(screen.getByRole("button", { name: "Batal, kembali ke Pengaturan" }))
		await waitFor(() => expect(router.state.location.pathname).toBe("/app/pengaturan"), LOAD)
		expect(saved.bodies).toEqual([])
	})
})
