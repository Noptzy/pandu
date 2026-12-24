import { render, screen, waitFor, within } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { layerActions, layersStore } from "@web/routes/peta/_stores/layers-store.ts"
import { createPetaWrapper } from "@web/test-utils/peta-hook-wrapper.ts"
import { beforeEach, describe, expect, it } from "vitest"
import { LayersPopover } from "../layers-popover.tsx"

beforeEach(() => layerActions.reset())

async function openTrigger() {
	const { wrapper } = createPetaWrapper()
	render(<LayersPopover />, { wrapper })
	return screen.getByRole("button", { name: "Lapisan peta" })
}

async function openPanel() {
	const { wrapper } = createPetaWrapper()
	render(<LayersPopover />, { wrapper })
	await userEvent.click(screen.getByRole("button", { name: "Lapisan peta" }))
	return screen.getByRole("dialog", { name: "Pilih lapisan peta" })
}

describe("LayersPopover", () => {
	it("tertutup sampai tombol Lapisan ditekan", () => {
		const { wrapper } = createPetaWrapper()
		render(<LayersPopover />, { wrapper })
		expect(screen.queryByRole("dialog")).toBeNull()
		expect(screen.getByRole("button", { name: "Lapisan peta" })).toHaveAttribute(
			"aria-expanded",
			"false",
		)
	})

	it("mengelompokkan titik usaha F&B dan penarik keramaian dengan jumlahnya", async () => {
		const panel = await openPanel()
		expect(within(panel).getByRole("heading", { name: "Titik usaha F&B" })).toBeVisible()
		expect(within(panel).getByRole("heading", { name: "Penarik keramaian" })).toBeVisible()
		expect(within(panel).getAllByRole("checkbox")).toHaveLength(7)
		expect(
			within(panel).getByRole("checkbox", { name: /Kafe/ }).closest("label"),
		).toHaveTextContent("Kafe1")
		expect(
			within(panel)
				.getByRole("checkbox", { name: /Kampus/ })
				.closest("label"),
		).toHaveTextContent("Kampus1")
		expect(within(panel).getByRole("checkbox", { name: /Mal/ }).closest("label")).toHaveTextContent(
			"Mal0",
		)
	})

	it("mencentang titik usaha dan mengosongkan penarik keramaian secara bawaan", async () => {
		const panel = await openPanel()
		for (const name of [/Kafe/, /Restoran/, /Kedai camilan/]) {
			expect(within(panel).getByRole("checkbox", { name })).toBeChecked()
		}
		for (const name of [/Kampus/, /Kantor/, /Mal/, /Sekolah/]) {
			expect(within(panel).getByRole("checkbox", { name })).not.toBeChecked()
		}
	})

	it("menyalakan penarik keramaian dan menyimpannya di store", async () => {
		const panel = await openPanel()
		await userEvent.click(within(panel).getByRole("checkbox", { name: /Kampus/ }))
		expect(layersStore.get().kampus).toBe(true)
		expect(within(panel).getByRole("checkbox", { name: /Kampus/ })).toBeChecked()
	})

	it("mematikan titik kafe", async () => {
		const panel = await openPanel()
		await userEvent.click(within(panel).getByRole("checkbox", { name: /Kafe/ }))
		expect(layersStore.get().kafe).toBe(false)
		expect(layersStore.get().resto).toBe(true)
	})

	it("memindahkan fokus ke dalam panel saat dibuka", async () => {
		const panel = await openPanel()
		await waitFor(() => expect(panel.contains(document.activeElement)).toBe(true))
	})

	it("menutup dengan Esc dan mengembalikan fokus ke tombol Lapisan", async () => {
		const trigger = await openTrigger()
		await userEvent.click(trigger)
		await screen.findByRole("dialog", { name: "Pilih lapisan peta" })
		await userEvent.keyboard("{Escape}")
		await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull())
		await waitFor(() => expect(trigger).toHaveFocus())
	})

	it("menutup dengan klik di luar panel dan mengembalikan fokus ke tombol", async () => {
		const trigger = await openTrigger()
		await userEvent.click(trigger)
		await screen.findByRole("dialog", { name: "Pilih lapisan peta" })
		await userEvent.click(document.body)
		await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull())
		await waitFor(() => expect(trigger).toHaveFocus())
	})

	it("menahan fokus di dalam panel saat Tab ditekan berulang", async () => {
		const panel = await openPanel()
		for (let step = 0; step < 12; step += 1) await userEvent.tab()
		expect(panel.contains(document.activeElement)).toBe(true)
	})

	it("bisa dioperasikan dengan papan ketik: buka, pindah, dan centang dengan spasi", async () => {
		const { wrapper } = createPetaWrapper()
		render(<LayersPopover />, { wrapper })
		await userEvent.tab()
		await userEvent.keyboard("{Enter}")
		const panel = screen.getByRole("dialog", { name: "Pilih lapisan peta" })
		await userEvent.tab()
		expect(within(panel).getAllByRole("checkbox")[0]).toHaveFocus()
		await userEvent.keyboard(" ")
		expect(layersStore.get().kafe).toBe(false)
	})

	it("ingat pilihan saat dibuka lagi", async () => {
		await openPanel()
		await userEvent.click(screen.getByRole("checkbox", { name: /Sekolah/ }))
		await userEvent.keyboard("{Escape}")
		await userEvent.click(screen.getByRole("button", { name: "Lapisan peta" }))
		expect(screen.getByRole("checkbox", { name: /Sekolah/ })).toBeChecked()
	})
})
