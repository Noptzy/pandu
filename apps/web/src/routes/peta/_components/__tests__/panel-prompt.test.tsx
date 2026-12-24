import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { PanelPrompt } from "../panel-prompt.tsx"

describe("PanelPrompt", () => {
	it("memberi petunjuk dan satu tindakan", async () => {
		const onAction = vi.fn()
		render(
			<PanelPrompt
				prompt={{ title: "Pilih kecamatan", hint: "Klik peta.", actionLabel: "Lihat", onAction }}
			/>,
		)
		expect(screen.getByText("Klik peta.")).toBeVisible()
		await userEvent.click(screen.getByRole("button", { name: "Lihat" }))
		expect(onAction).toHaveBeenCalledOnce()
	})

	it("tanpa tombol bila tidak ada tindakan", () => {
		render(
			<PanelPrompt
				prompt={{ title: "Pilih kecamatan", hint: "", actionLabel: "Lihat", onAction: null }}
			/>,
		)
		expect(screen.queryByRole("button")).toBeNull()
	})
})
