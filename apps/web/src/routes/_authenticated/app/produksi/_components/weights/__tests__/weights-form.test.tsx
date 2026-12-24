import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import type { WeightsView } from "@web/routes/_authenticated/app/produksi/_hooks/use-weights.ts"
import { describe, expect, it, vi } from "vitest"
import { WeightsForm } from "../weights-form.tsx"

function setup(overrides: Partial<WeightsView> = {}) {
	const view = {
		choices: [
			{ id: "terlaris", label: "Fokus terlaris" },
			{ id: "untung", label: "Fokus keuntungan" },
		],
		choice: "terlaris",
		total: 100,
		max: 60,
		fields: [{ key: "jual", label: "Rata-rata penjualan", hint: "Makin tinggi", value: 35 }],
		change: vi.fn(),
		choose: vi.fn(),
		reset: vi.fn(),
		submit: vi.fn(),
		isSaving: false,
		isDirty: false,
		...overrides,
	} as unknown as WeightsView
	render(<WeightsForm view={view} />)
	return { view, user: userEvent.setup() }
}

describe("WeightsForm", () => {
	it("meneruskan pilihan, geseran, simpan, dan kembali", async () => {
		const { view, user } = setup({ isDirty: true })
		await user.click(screen.getByRole("radio", { name: "Fokus keuntungan" }))
		expect(view.choose).toHaveBeenCalledWith("untung")
		screen.getByRole("slider", { name: "Rata-rata penjualan" }).focus()
		await user.keyboard("{ArrowRight}")
		expect(view.change).toHaveBeenCalledWith("jual", 40)
		await user.click(screen.getByRole("button", { name: "Simpan bobot" }))
		await user.click(screen.getByRole("button", { name: "Kembalikan ke fokus terlaris" }))
		expect(view.submit).toHaveBeenCalledOnce()
		expect(view.reset).toHaveBeenCalledOnce()
		expect(screen.getByText("Total 100")).toBeInTheDocument()
	})

	it("tidak bisa menyimpan selama belum ada yang diubah", async () => {
		const { view, user } = setup()
		const save = screen.getByRole("button", { name: "Simpan bobot" })
		expect(save).toBeDisabled()
		await user.click(save)
		expect(view.submit).not.toHaveBeenCalled()
		expect(screen.queryByText("Perubahan belum disimpan")).toBeNull()
	})

	it("mengingatkan perubahan yang belum disimpan", () => {
		setup({ isDirty: true })
		expect(screen.getByText("Perubahan belum disimpan")).toBeInTheDocument()
	})
})
