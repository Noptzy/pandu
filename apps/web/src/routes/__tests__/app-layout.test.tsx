import { configure, screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { apiServer, setupApiServer } from "@web/test-utils/api-server"
import { FRESH_SESSION, ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures"
import { mockSession, recordBodies } from "@web/test-utils/auth-server"
import { renderAt } from "@web/test-utils/render-app"
import { HttpResponse, http } from "msw"
import { beforeAll, beforeEach, describe, expect, it, vi } from "vitest"

vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

setupApiServer()

async function menu() {
	return within(await screen.findByRole("navigation", { name: "Menu dashboard" }))
}

async function pickFromMenu(user: ReturnType<typeof userEvent.setup>, name: string) {
	await user.click(await screen.findByRole("button", { name: /^Menu usaha/ }))
	await user.click(await screen.findByRole("menuitem", { name }))
}

describe("kerangka /app", { timeout: 30000 }, () => {
	beforeAll(() => {
		configure({ asyncUtilTimeout: 15000 })
	})

	beforeEach(() => {
		mockSession(ONBOARDED_SESSION)
	})

	it.each([
		["/app/ringkasan", "Ringkasan"],
		["/app/peta", "Peta"],
		["/app/produksi", "Produksi"],
		["/app/chat", "Chat"],
	])("menyalakan menu %s", async (url, label) => {
		renderAt(url)
		const current = (await menu())
			.getAllByRole("link")
			.filter((link) => link.hasAttribute("aria-current"))
		expect(current).toHaveLength(1)
		expect(current[0]).toHaveTextContent(label)
	})

	it("tidak menyalakan menu apa pun di halaman pengaturan", async () => {
		renderAt("/app/pengaturan")
		for (const link of (await menu()).getAllByRole("link")) {
			expect(link).not.toHaveAttribute("aria-current")
		}
	})

	it("menaruh isi halaman di area utama", async () => {
		renderAt("/app/produksi")
		const main = await screen.findByRole("main")
		expect(within(main).getByRole("heading", { level: 1, name: "Produksi" })).toBeInTheDocument()
	})

	it("menampilkan nama usaha nyata dan inisialnya di menu usaha, tanpa angka izin", async () => {
		renderAt("/app/chat")
		const card = await screen.findByRole("button", { name: "Menu usaha Kopi Senja" })
		expect(card).toHaveTextContent("KS")
		expect(card).toHaveTextContent("Kopi Senja")
		expect(screen.queryByText(/menunggu izin/)).toBeNull()
	})

	it("memakai nama usaha pemilik yang sedang masuk, bukan nama lain", async () => {
		mockSession({
			...ONBOARDED_SESSION,
			business: { ...ONBOARDED_SESSION.business, name: "Warung Bu Tini" },
		})
		renderAt("/app/chat")
		expect(
			await screen.findByRole("button", { name: "Menu usaha Warung Bu Tini" }),
		).toHaveTextContent("WB")
	})

	it("berpindah halaman lewat menu dan menyalakan menu yang baru", async () => {
		const user = userEvent.setup()
		const router = renderAt("/app/chat")
		await user.click((await menu()).getByRole("link", { name: "Peta" }))
		expect(await screen.findByRole("heading", { level: 1, name: "Peta" })).toBeInTheDocument()
		expect(router.state.location.pathname).toBe("/app/peta")
		expect((await menu()).getByRole("link", { name: "Peta" })).toHaveAttribute(
			"aria-current",
			"page",
		)
	})

	it("membuka Pengaturan dari menu usaha", async () => {
		const user = userEvent.setup()
		const router = renderAt("/app/chat")
		await pickFromMenu(user, "Pengaturan")
		expect(await screen.findByRole("heading", { level: 1, name: "Pengaturan" })).toBeInTheDocument()
		expect(router.state.location.pathname).toBe("/app/pengaturan")
	})

	it("keluar mencabut sesi, membersihkan cache dan membawa pengguna ke halaman masuk", async () => {
		const user = userEvent.setup()
		const seen = recordBodies("post", "/api/auth/logout", () => {
			mockSession(null)
			return new HttpResponse(null, { status: 204 })
		})
		const router = renderAt("/app/chat")
		await pickFromMenu(user, "Keluar")
		await waitFor(() => expect(router.state.location.pathname).toBe("/masuk"))
		expect(await screen.findByRole("heading", { level: 1, name: /^Masuk/ })).toBeInTheDocument()
		expect(seen.bodies).toHaveLength(1)
		expect(screen.queryByRole("navigation", { name: "Menu dashboard" })).toBeNull()
	})

	it("keluar yang gagal karena jaringan putus tetap di halaman dan tidak berpura-pura sudah keluar", async () => {
		const user = userEvent.setup()
		apiServer.use(http.post("/api/auth/logout", () => HttpResponse.error()))
		const router = renderAt("/app/chat")
		await pickFromMenu(user, "Keluar")
		expect(await screen.findByText("Belum berhasil keluar")).toBeInTheDocument()
		expect(router.state.location.pathname).toBe("/app/chat")
	})

	it("tidak memakai kerangka di halaman publik", async () => {
		mockSession(null)
		renderAt("/masuk")
		await screen.findByRole("heading", { level: 1, name: /^Masuk/ })
		expect(screen.queryByRole("navigation", { name: "Menu dashboard" })).toBeNull()
	})

	it("tidak memakai kerangka di halaman sambutan", async () => {
		mockSession(FRESH_SESSION)
		renderAt("/sambutan")
		await screen.findByRole("heading", { level: 1 })
		expect(screen.queryByRole("navigation", { name: "Menu dashboard" })).toBeNull()
	})
})
