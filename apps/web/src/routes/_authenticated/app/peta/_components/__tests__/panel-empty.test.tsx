import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { PanelEmpty } from "../panel-empty.tsx"

describe("PanelEmpty", () => {
	it("menampilkan judul yang bisa difokuskan dan petunjuknya", () => {
		render(<PanelEmpty title="Pilih kecamatan" text={"x".repeat(300)} />)
		expect(screen.getByRole("heading", { name: "Pilih kecamatan" })).toHaveAttribute(
			"tabindex",
			"-1",
		)
		expect(screen.getByText("x".repeat(300))).toBeInTheDocument()
	})
})
