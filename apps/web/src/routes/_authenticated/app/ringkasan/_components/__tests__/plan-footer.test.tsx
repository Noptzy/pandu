import { screen } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { renderPart } from "@web/test-utils/render-part.tsx"
import type { ComponentProps } from "react"
import { describe, expect, it, vi } from "vitest"
import { PlanFooter } from "../plan-footer.tsx"

setupApiServer()

const show = (changes: Partial<ComponentProps<typeof PlanFooter>> = {}) =>
	renderPart(
		<PlanFooter
			note="Tidak dibuat: Dimsum Ayam"
			day="25 Desember"
			isUsed={false}
			isSending={false}
			onUse={vi.fn()}
			{...changes}
		/>,
		"Lihat hitungannya",
	)

describe("PlanFooter", { timeout: 20_000 }, () => {
	it("memakai rencana lewat satu tombol", async () => {
		const onUse = vi.fn()
		const { user } = await show({ onUse })
		await user.click(screen.getByRole("button", { name: "Pakai rencana" }))
		expect(onUse).toHaveBeenCalledOnce()
	})

	it("mengganti tombol dengan hasil setelah dipakai", async () => {
		await show({ isUsed: true })
		expect(screen.getByRole("status")).toHaveTextContent("Rencana 25 Desember dipakai")
		expect(screen.queryByRole("button")).toBeNull()
	})

	it("menahan tekan kedua selama dikirim", async () => {
		const onUse = vi.fn()
		const { user } = await show({ isSending: true, onUse })
		await user.click(screen.getByRole("button", { name: /Pakai rencana/ }))
		expect(onUse).not.toHaveBeenCalled()
	})
})
