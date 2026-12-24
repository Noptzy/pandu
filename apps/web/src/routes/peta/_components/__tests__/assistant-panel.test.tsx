import { screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { resetAssistant } from "@web/components/features/assistant"
import { frame, mockAssistant } from "@web/components/features/assistant/__tests__/assistant-sse.ts"
import { resetFakes } from "@web/components/features/map/__tests__/fake-maplibre.ts"
import { mapActions } from "@web/routes/peta/_stores/map-store.ts"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { openPeta, searchOf } from "@web/test-utils/open-peta.tsx"
import { mockPetaApi } from "@web/test-utils/peta-fixtures.ts"
import { renderPeta } from "@web/test-utils/render-peta.tsx"
import { beforeEach, describe, expect, it, vi } from "vitest"

vi.mock(
	"maplibre-gl",
	async () => await import("@web/components/features/map/__tests__/fake-maplibre.ts"),
)

setupApiServer()

beforeEach(() => {
	resetFakes()
	resetAssistant()
	mapActions.reset()
	mockPetaApi()
	Element.prototype.scrollIntoView = vi.fn()
})

vi.setConfig({ testTimeout: 30_000 })

describe("panel Tanya asisten di peta", () => {
	it("langsung menjalankan ?tanya= lalu membersihkan alamat dan menggerakkan peta", async () => {
		const bodies = mockAssistant([
			frame("plan", { steps: [{ id: "s1", title: "Menghitung skor" }] }),
			frame("step", {
				id: "s1",
				status: "done",
				detail: "30 kecamatan",
				map: { mode: "makan", select: 11, compare: [] },
			}),
			frame("answer", { text: "Coblong layak dicek.", mode: "model" }),
		])
		const { router } = renderPeta("/peta?tanya=Cari%20area%20terbaik")
		expect(await screen.findByText("Coblong layak dicek.", {}, { timeout: 15_000 })).toBeVisible()
		expect(screen.getByRole("tab", { name: "Tanya asisten" })).toHaveAttribute(
			"aria-selected",
			"true",
		)
		await waitFor(() => expect(searchOf(router)).toEqual({ mode: "makan", area: 11 }))
		expect(bodies).toHaveLength(1)
		expect(bodies[0]).toMatchObject({ message: "Cari area terbaik" })
	})

	it("menyapa pengunjung dan mengajak masuk saat minta menyimpan", async () => {
		mockAssistant([
			frame("signin", { title: "Butuh akun untuk menyimpan", description: "Daftar dulu." }),
			frame("answer", { text: "Belum disimpan.", mode: "local" }),
		])
		const { user } = await openPeta()
		await user.click(screen.getByRole("tab", { name: "Tanya asisten" }))
		const panel = screen.getByRole("tabpanel")
		expect(within(panel).getByRole("heading", { name: "Mau buka usaha di mana?" })).toBeVisible()
		await user.type(within(panel).getByRole("textbox"), "Simpan Coblong{Enter}")
		expect(await within(panel).findByRole("link", { name: "Daftar gratis" })).toBeVisible()
		expect(within(panel).queryByText(/disimpan ke daftar incaran/)).toBeNull()
	})

	it("mempertahankan percakapan saat pindah tab", async () => {
		mockAssistant([frame("answer", { text: "Jawaban tersimpan.", mode: "model" })])
		const { user } = await openPeta()
		await user.click(screen.getByRole("tab", { name: "Tanya asisten" }))
		await user.type(screen.getByRole("textbox", { name: /Tulis pertanyaan/ }), "halo{Enter}")
		expect(await screen.findByText("Jawaban tersimpan.")).toBeVisible()
		await user.click(screen.getByRole("tab", { name: "Daftar kecamatan" }))
		await user.click(screen.getByRole("tab", { name: "Tanya asisten" }))
		expect(screen.getByText("Jawaban tersimpan.")).toBeVisible()
	})

	it("tidak menjalankan ulang pertanyaan dari halaman depan saat memilih kecamatan", async () => {
		const bodies = mockAssistant([frame("answer", { text: "Siap.", mode: "local" })])
		const { router } = renderPeta("/peta?tanya=kopi%20dekat%20kampus")
		const user = userEvent.setup()
		expect(await screen.findByText("Siap.", {}, { timeout: 15_000 })).toBeVisible()
		await user.click(screen.getByRole("tab", { name: "Daftar kecamatan" }))
		await user.click(screen.getByRole("option", { name: /Cibiru/ }))
		await waitFor(() => expect(searchOf(router)).toEqual({ area: 9 }))
		expect(bodies).toHaveLength(1)
	})
})
