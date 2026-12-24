import { render, screen, waitFor } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { Menu, MenuDivider, MenuItem } from "../menu.tsx"

function show(onSelect = vi.fn()) {
	render(
		<Menu label="Menu usaha" triggerLabel="Buka menu" trigger="KS">
			<MenuItem label="Pengaturan" icon="gear" onSelect={onSelect} />
			<MenuDivider />
			<MenuItem label="Keluar" isDisabled onSelect={onSelect} />
		</Menu>,
	)
	return { onSelect, trigger: screen.getByRole("button", { name: "Buka menu" }) }
}

describe("Menu", () => {
	it("bisa dibuka, dipilih, dan ditutup lewat papan ketik", async () => {
		const { onSelect, trigger } = show()
		const user = userEvent.setup()
		await user.tab()
		await user.keyboard("{Enter}")
		expect(await screen.findByRole("menu")).toBeVisible()
		await user.keyboard("{Enter}")
		expect(onSelect).toHaveBeenCalledOnce()
		await waitFor(() => expect(trigger).toHaveFocus())
	})

	it("tidak menjalankan pilihan yang dimatikan", async () => {
		const { onSelect, trigger } = show()
		const user = userEvent.setup()
		await user.click(trigger)
		await user.click(await screen.findByRole("menuitem", { name: "Keluar" }))
		expect(onSelect).not.toHaveBeenCalled()
	})
})
