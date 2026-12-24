import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { SuggestionList } from "../suggestion-list.tsx"

describe("SuggestionList", () => {
	it("mengirim pertanyaan yang ditekan", async () => {
		const onPick = vi.fn()
		render(<SuggestionList questions={["Susun produksi", "Cari area"]} onPick={onPick} />)
		await userEvent.click(screen.getByRole("button", { name: "Cari area" }))
		expect(onPick).toHaveBeenCalledExactlyOnceWith("Cari area")
	})

	it("mematahkan pertanyaan tanpa spasi", () => {
		const question = "Bandingkan".repeat(30)
		render(<SuggestionList questions={[question]} onPick={vi.fn()} />)
		expect(screen.getByText(question)).toHaveClass("min-w-0", "[overflow-wrap:anywhere]")
	})
})
