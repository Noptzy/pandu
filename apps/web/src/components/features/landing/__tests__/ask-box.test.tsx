import { screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { renderInRouter } from "@web/test-utils/render-app.tsx"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { AskBox } from "../ask-box.tsx"
import { landingActions } from "../landing-store.ts"

beforeEach(() => landingActions.reset())

async function mount() {
	const router = renderInRouter(<AskBox />)
	const navigate = vi.spyOn(router, "navigate").mockResolvedValue(undefined)
	const box = await screen.findByRole("textbox", { name: "Tulis pertanyaan untuk asisten" })
	return { navigate, box, user: userEvent.setup() }
}

describe("AskBox", () => {
	it("berupa formulir berlabel dengan batas panjang", async () => {
		const { box } = await mount()
		expect(screen.getByRole("form", { name: "Tanya asisten PANDU" })).toBeInTheDocument()
		expect(box).toHaveAttribute("maxlength", "300")
		expect(box).toHaveAttribute("placeholder", "Mau buka usaha apa, di mana?")
	})

	it("menyalakan tombol kirim hanya saat ada tulisan", async () => {
		const { box, navigate, user } = await mount()
		const send = screen.getByRole("button", { name: "Kirim" })
		expect(send).toBeDisabled()
		await user.type(box, "warung makan")
		expect(send).toBeEnabled()
		await user.click(send)
		expect(navigate).toHaveBeenCalledWith({ to: "/peta", search: { tanya: "warung makan" } })
	})

	it("membuat baris baru dengan Shift+Enter", async () => {
		const { box, navigate, user } = await mount()
		await user.type(box, "satu{Shift>}{Enter}{/Shift}dua")
		expect(box).toHaveValue("satu\ndua")
		expect(navigate).not.toHaveBeenCalled()
	})
})
