import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import type { SalesImportModel } from "@web/routes/_authenticated/app/produksi/_hooks/use-sales-import.ts"
import { describe, expect, it, vi } from "vitest"
import { SalesImport } from "../sales-import.tsx"

function setup(changes: Partial<SalesImportModel> = {}) {
	const upload: SalesImportModel = {
		pick: vi.fn(),
		pickLabel: "Pilih file CSV atau Excel",
		isChecking: false,
		isSaving: false,
		problem: null,
		view: null,
		save: vi.fn(),
		cancel: vi.fn(),
		...changes,
	}
	render(<SalesImport upload={upload} />)
	return upload
}

describe("SalesImport", () => {
	it("meneruskan file yang dipilih", async () => {
		const upload = setup()
		const input = document.querySelector<HTMLInputElement>('input[type="file"]')
		if (!input) throw new Error("isian file tidak ada")
		const file = new File(["tanggal"], "jual.csv")
		await userEvent.upload(input, file)
		expect(upload.pick).toHaveBeenCalledWith(file)
	})

	it("menjelaskan kenapa file ditolak", () => {
		setup({ problem: "Pakai file CSV atau Excel" })
		expect(screen.getByRole("alert")).toHaveTextContent("Pakai file CSV atau Excel")
	})

	it("menyebut sedang memeriksa", () => {
		setup({ isChecking: true, pickLabel: "Sedang memeriksa file" })
		expect(screen.getByRole("button", { name: /Sedang memeriksa file/ })).toBeInTheDocument()
	})

	it("memicu unduh contoh CSV dari kartu impor", async () => {
		const sample = { download: vi.fn(), isPreparing: false }
		const upload: SalesImportModel = {
			pick: vi.fn(),
			pickLabel: "Pilih file CSV atau Excel",
			isChecking: false,
			isSaving: false,
			problem: null,
			view: null,
			save: vi.fn(),
			cancel: vi.fn(),
		}
		render(<SalesImport upload={upload} sample={sample} />)
		await userEvent.click(screen.getByRole("button", { name: "Unduh contoh CSV" }))
		expect(sample.download).toHaveBeenCalledOnce()
	})
})
