import { screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { clearToasts } from "@web/components/ui"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures.ts"
import { mockServerError, mockSession } from "@web/test-utils/auth-server.ts"
import { renderPeta } from "@web/test-utils/render-peta.tsx"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { mockDashboardApi, resetDashboard, watchlistItem } from "./dashboard-harness.ts"

vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

setupApiServer()

const LOAD = { timeout: 15_000 }

beforeEach(() => {
	resetDashboard()
	clearToasts()
	mockSession(ONBOARDED_SESSION)
})

async function open(url = "/app/peta") {
	const view = renderPeta(url)
	const panel = await screen.findByRole(
		"complementary",
		{ name: "Rincian, incaran, dan perbandingan" },
		LOAD,
	)
	return { ...view, panel: within(panel), user: userEvent.setup() }
}

describe("halaman peta dashboard", { timeout: 30_000 }, () => {
	it("membuka kecamatan usaha sendiri, menyimpannya, lalu menghapusnya setelah konfirmasi", async () => {
		const api = mockDashboardApi()
		const { panel, user } = await open()

		expect(await panel.findByRole("heading", { name: "Cibeunying Kidul" }, LOAD)).toBeVisible()
		await user.click(panel.getByRole("button", { name: "Simpan ke incaran" }))
		expect(await panel.findByRole("button", { name: "Sudah di incaran" }, LOAD)).toBeDisabled()
		expect(api.saved).toEqual([{ areaId: 3, profile: "kopi", note: "Disimpan dari peta" }])

		await user.click(panel.getByRole("tab", { name: /Incaran/ }))
		await user.click(
			await panel.findByRole("button", { name: "Hapus Cibeunying Kidul dari incaran" }),
		)
		const dialog = await screen.findByRole("alertdialog").catch(() => screen.getByRole("dialog"))
		expect(api.removed).toEqual([])
		await user.click(within(dialog).getByRole("button", { name: "Hapus" }))

		expect(await panel.findByText("Belum ada area incaran", {}, LOAD)).toBeVisible()
		expect(api.removed).toEqual(["w-new"])
	})

	it("membatalkan penghapusan tanpa mengubah data", async () => {
		const api = mockDashboardApi({ watchlist: [watchlistItem()] })
		const { panel, user } = await open("/app/peta?tab=incaran")

		await user.click(await panel.findByRole("button", { name: "Hapus Coblong dari incaran" }))
		await user.click(screen.getByRole("button", { name: "Batal" }))

		await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull())
		expect(panel.getByText("Kedai kopi, dekat kampus")).toBeVisible()
		expect(api.removed).toEqual([])
	})

	it("membandingkan dua kecamatan yang dipilih dari pencarian", async () => {
		mockDashboardApi()
		apiServer.use(
			http.get("/api/areas/compare", ({ request }) => {
				const ids = new URL(request.url).searchParams.get("ids")
				return HttpResponse.json({ data: { areas: [], winner: { id: -1 }, summary: ids } })
			}),
		)
		const { panel, user } = await open()

		await user.click(await panel.findByRole("button", { name: "Bandingkan" }, LOAD))
		await user.type(screen.getByRole("textbox", { name: "Cari kecamatan" }), "coblong{Enter}")
		expect(await panel.findByRole("heading", { name: "Coblong" }, LOAD)).toBeVisible()
		await user.click(panel.getByRole("button", { name: "Bandingkan" }))
		await user.click(panel.getByRole("tab", { name: /Bandingkan/ }))

		expect(await panel.findByRole("button", { name: /Minta asisten/ }, LOAD)).toBeVisible()
	})

	it("menjelaskan tautan ke kecamatan yang tidak ada", async () => {
		mockDashboardApi()
		const { panel, user, router } = await open("/app/peta?area=99")

		expect(await panel.findByText("Kecamatan di tautan ini tidak ada", {}, LOAD)).toBeVisible()
		await user.click(panel.getByRole("button", { name: "Hapus pilihan" }))
		await waitFor(() => expect(router.state.location.search).toEqual({}))
	})

	it("menampilkan galat berbahasa biasa saat data peta gagal dimuat", async () => {
		mockDashboardApi()
		mockServerError("get", "/api/map/areas")
		renderPeta("/app/peta")

		expect(
			await screen.findByRole("heading", { name: "Peta belum bisa dimuat" }, LOAD),
		).toBeVisible()
		expect(screen.getByRole("button", { name: "Coba lagi" })).toBeVisible()
		expect(document.body).not.toHaveTextContent("Rincian dari server")
	})
})
