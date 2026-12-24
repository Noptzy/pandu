import { screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import type { ComponentProps } from "react"
import { describe, expect, it, vi } from "vitest"
import { BusinessMenu } from "../business-menu.tsx"

setupApiServer()

async function open(changes: Partial<ComponentProps<typeof BusinessMenu>> = {}) {
	const onLogout = vi.fn()
	renderInRouter(
		<BusinessMenu
			name="Kopi Senja"
			district="Kiaracondong"
			isLoggingOut={false}
			onLogout={onLogout}
			{...changes}
		/>,
	)
	const user = userEvent.setup()
	const trigger = await screen.findByRole("button", { name: /^Menu usaha/ })
	await user.click(trigger)
	return { onLogout, trigger, user }
}

describe("BusinessMenu", () => {
	it("memuat Pengaturan dan Keluar", async () => {
		const { onLogout, user } = await open()
		expect(screen.getAllByRole("menuitem").map((item) => item.textContent)).toEqual([
			"Pengaturan",
			"Keluar",
		])
		await user.click(screen.getByRole("menuitem", { name: "Keluar" }))
		expect(onLogout).toHaveBeenCalledOnce()
	})

	it("menahan Keluar kedua selama permintaan berjalan", async () => {
		const { onLogout, user } = await open({ isLoggingOut: true })
		await user.click(screen.getByRole("menuitem", { name: "Keluar" }))
		expect(onLogout).not.toHaveBeenCalled()
	})

	it("memakai kerangka selama nama belum ada", async () => {
		const { trigger } = await open({ name: null, district: null })
		expect(trigger.querySelector("[data-skeleton]")).not.toBeNull()
	})
})
