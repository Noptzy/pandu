import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { CardSection } from "../card-section.tsx"

describe("CardSection", () => {
	it("menjadi wilayah bernama dengan judul tingkat tiga", () => {
		render(
			<CardSection title="Kenapa skornya begini">
				<p>Isi</p>
			</CardSection>,
		)
		expect(screen.getByRole("region", { name: "Kenapa skornya begini" })).toHaveTextContent("Isi")
		expect(screen.getByRole("heading", { level: 3 })).toBeVisible()
	})
})
