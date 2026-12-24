import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { makePriority } from "@web/routes/_authenticated/app/produksi/__tests__/priority-fixtures.ts"
import { toPlanDialog } from "@web/routes/_authenticated/app/produksi/_data/plan-dialog-view.ts"
import type { PlanDialogModel } from "@web/routes/_authenticated/app/produksi/_hooks/use-plan-dialog.ts"
import { describe, expect, it, vi } from "vitest"
import { PlanDialog } from "../plan-dialog.tsx"

function setup(overrides: Partial<PlanDialogModel> = {}) {
	const plan: PlanDialogModel = {
		isReady: true,
		isUsed: false,
		isSending: false,
		take: vi.fn(),
		isOpen: true,
		open: vi.fn(),
		setOpen: vi.fn(),
		view: toPlanDialog(makePriority()),
		...overrides,
	}
	render(<PlanDialog plan={plan} />)
	return { plan, user: userEvent.setup() }
}

describe("PlanDialog", () => {
	it("menunjukkan jumlah tiap menu dan alasan yang dilewati sebelum dipakai", async () => {
		const { plan, user } = setup()
		expect(screen.getByRole("dialog")).toHaveAccessibleName("Pakai rencana ini untuk besok?")
		expect(screen.getByText("40 gelas")).toBeVisible()
		expect(screen.getByText(/^Dimsum Ayam tidak dibuat\./)).toBeVisible()
		expect(plan.take).not.toHaveBeenCalled()
		await user.click(screen.getByRole("button", { name: "Pakai rencana" }))
		expect(plan.take).toHaveBeenCalledOnce()
	})

	it("bisa ditutup tanpa memutuskan", async () => {
		const { plan, user } = setup()
		await user.click(screen.getByRole("button", { name: "Batal" }))
		expect(plan.setOpen).toHaveBeenCalledWith(false)
		expect(plan.take).not.toHaveBeenCalled()
	})

	it("menahan tombol selama rencana dikirim", () => {
		setup({ isSending: true })
		expect(screen.getByRole("button", { name: "Batal" })).toBeDisabled()
	})

	it("tidak tampil saat tertutup", () => {
		setup({ isOpen: false, view: null })
		expect(screen.queryByRole("dialog")).toBeNull()
	})
})
