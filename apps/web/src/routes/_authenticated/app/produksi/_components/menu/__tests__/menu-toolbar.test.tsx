import { configure, render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { MenuToolbar } from "../menu-toolbar.tsx"

configure({ asyncUtilTimeout: 5000 })
vi.setConfig({ testTimeout: 30_000 })

const filters = () => ({
	text: "",
	changeText: vi.fn(),
	category: "semua",
	changeCategory: vi.fn(),
	sort: "laku" as const,
	changeSort: vi.fn(),
	clear: vi.fn(),
})

describe("MenuToolbar", () => {
	it("mencari, menyaring, dan mengurutkan", async () => {
		const model = filters()
		const user = userEvent.setup()
		render(<MenuToolbar filters={model} />)
		await user.type(screen.getByRole("searchbox", { name: "Cari menu" }), "k")
		await user.click(screen.getByRole("radio", { name: "Camilan" }))
		await user.click(screen.getByRole("button", { name: /Paling laku/ }))
		await user.click(screen.getByRole("option", { name: "Margin terbesar" }))
		expect(model.changeText).toHaveBeenCalledWith("k")
		expect(model.changeCategory).toHaveBeenCalledWith("camilan")
		expect(model.changeSort).toHaveBeenCalledWith("margin")
	})
})
