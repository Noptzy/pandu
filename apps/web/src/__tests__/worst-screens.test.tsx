import { configure, screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { SESSION_EXPIRED_TOAST } from "@web/libs/auth/session-expiry.ts"
import { problemResponse } from "@web/test-utils/api-handlers.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { menuItem, pageOf } from "@web/test-utils/kitchen-fixtures.ts"
import { OPEN_APP_TIMEOUT_MS, openApp } from "@web/test-utils/open-app.tsx"
import { HttpResponse, http } from "msw"
import { afterEach, describe, expect, it, vi } from "vitest"

configure({ asyncUtilTimeout: 10_000 })
vi.setConfig({ testTimeout: 60_000 })

setupApiServer()
afterEach(() => clearToasts())

const MENU_PATH = "/app/produksi?tab=menu"
const slow = { timeout: OPEN_APP_TIMEOUT_MS }

function serveMenu(items: ReturnType<typeof menuItem>[], meta: Record<string, unknown> = {}) {
	const seen: URL[] = []
	apiServer.use(
		http.get("/api/menu", ({ request }) => {
			seen.push(new URL(request.url))
			return HttpResponse.json(pageOf(items, meta))
		}),
	)
	return seen
}

async function openMenu() {
	const app = await openApp(MENU_PATH)
	return { ...app, user: userEvent.setup() }
}

describe("daftar menu: kosong, satu, banyak", () => {
	it("menampilkan keadaan kosong yang berbeda dari keadaan gagal", async () => {
		serveMenu([])
		await openMenu()
		expect(await screen.findByText("Belum ada menu", undefined, slow)).toBeVisible()
		expect(screen.queryByText("Daftar menu belum bisa dimuat")).toBeNull()
	})

	it("menampilkan satu baris", async () => {
		serveMenu([menuItem()])
		await openMenu()
		expect(await screen.findByRole("button", { name: "Ubah Es Kopi Susu" }, slow)).toBeVisible()
	})

	it("tetap selesai digambar saat server mengirim seribu baris", async () => {
		const many = Array.from({ length: 1000 }, (_, index) =>
			menuItem({ id: `menu-${index}`, name: `Menu ${index}` }),
		)
		const seen = serveMenu(many, { totalItems: 1000, totalPages: 100, hasNext: true })
		await openMenu()
		await screen.findByText("Menu 999", undefined, { timeout: 30_000 })
		expect(seen[0]?.searchParams.get("pageSize")).toBe("10")
	})
})

describe("isi yang bermusuhan", () => {
	it("menulis nama 200 huruf, emoji, dan markup apa adanya sebagai teks", async () => {
		const long = `Kopi 🙂 ${"Panjang".repeat(28)}`
		const markup = '<img src=x onerror="alert(1)">'
		serveMenu([menuItem({ name: long }), menuItem({ id: "menu-2", name: markup })])
		await openMenu()
		expect(await screen.findByText(long, undefined, slow)).toBeVisible()
		expect(screen.getByText(markup)).toBeVisible()
		expect(document.querySelector('img[src="x"]')).toBeNull()
	})

	it("mengirim % dan _ di pencarian sebagai huruf biasa", async () => {
		const seen = serveMenu([menuItem()])
		const { user } = await openMenu()
		await user.type(await screen.findByRole("searchbox", { name: "Cari menu" }, slow), "50%_")
		await waitFor(() => expect(seen.at(-1)?.searchParams.get("search")).toBe("50%_"))
	})
})

describe("ditolak dan sesi habis", () => {
	it("menampilkan pesan di tempat saat daftar dijawab 403, bukan layar kosong", async () => {
		apiServer.use(http.get("/api/menu", () => problemResponse({ status: 403, code: "FORBIDDEN" })))
		await openMenu()
		expect(await screen.findByText("Daftar menu belum bisa dimuat", undefined, slow)).toBeVisible()
		expect(screen.getByRole("button", { name: "Menu usaha Kopi Senja" })).toBeVisible()
		expect(screen.queryByText("Rincian dari server.")).toBeNull()
	})

	it("memperingatkan dan menyimpan alamat balik saat sesi habis di tengah formulir", async () => {
		serveMenu([menuItem()])
		apiServer.use(
			http.post("/api/menu", () => problemResponse({ status: 401, code: "UNAUTHORIZED" })),
		)
		const { user, router } = await openMenu()
		await user.click(await screen.findByRole("button", { name: "Tambah menu" }, slow))
		const dialog = within(await screen.findByRole("dialog"))
		await user.type(dialog.getByRole("textbox", { name: "Nama menu" }), "Es Kopi Pandan")
		await user.type(dialog.getByRole("textbox", { name: "Harga jual (Rp)" }), "20000")
		await user.type(dialog.getByRole("textbox", { name: "Modal per porsi (Rp)" }), "8000")
		await user.type(dialog.getByRole("textbox", { name: "Stok sekarang" }), "0")
		await user.click(dialog.getByRole("button", { name: "Periksa" }))
		await user.click(await dialog.findByRole("button", { name: "Simpan menu" }))

		await waitFor(() => expect(router.state.location.pathname).toBe("/masuk"), slow)
		expect(router.state.location.search).toMatchObject({ redirect: MENU_PATH })
		expect(toastStore.get().items.map((item) => item.title)).toContain(SESSION_EXPIRED_TOAST.title)
	})
})

describe("hanya dengan papan ketik", () => {
	it("menambah menu dari membuka dialog sampai tersimpan", async () => {
		serveMenu([menuItem()])
		let sent: unknown = null
		apiServer.use(
			http.post("/api/menu", async ({ request }) => {
				sent = await request.json()
				return HttpResponse.json({ data: menuItem() }, { status: 201 })
			}),
		)
		const { user } = await openMenu()
		const add = await screen.findByRole("button", { name: "Tambah menu" }, slow)
		const reach = async (target: () => HTMLElement) => {
			for (let step = 0; step < 60 && document.activeElement !== target(); step += 1) {
				await user.tab()
			}
			expect(target()).toHaveFocus()
		}
		await reach(() => add)
		await user.keyboard("{Enter}")
		const dialog = within(await screen.findByRole("dialog"))
		const box = (name: string) => () => dialog.getByRole("textbox", { name })
		await reach(box("Nama menu"))
		await user.keyboard("Teh Manis")
		await reach(box("Harga jual (Rp)"))
		await user.keyboard("8000")
		await reach(box("Modal per porsi (Rp)"))
		await user.keyboard("3000")
		await reach(box("Stok sekarang"))
		await user.keyboard("5{Enter}")
		await reach(() => dialog.getByRole("button", { name: "Simpan menu" }))
		await user.keyboard("{Enter}")

		await waitFor(() => expect(sent).toMatchObject({ name: "Teh Manis", price: 8000 }))
		await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull())
	})
})
