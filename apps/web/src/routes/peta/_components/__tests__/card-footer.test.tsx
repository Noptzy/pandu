import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { CardFooter } from "../card-footer.tsx"

describe("CardFooter", () => {
	it("menampung tombol, boleh turun baris, dan tidak ikut menggulir", () => {
		render(
			<CardFooter>
				<button type="button">Satu</button>
				<button type="button">Dua</button>
			</CardFooter>,
		)
		const parent = screen.getByRole("button", { name: "Satu" }).parentElement
		expect(parent).toHaveClass("flex-wrap", "flex-none", "border-t")
		expect(parent?.children).toHaveLength(2)
	})
})
