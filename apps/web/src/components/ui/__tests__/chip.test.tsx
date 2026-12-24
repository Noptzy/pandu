import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { Chip } from "../chip.tsx"

describe("Chip", () => {
	it("renders its label with the medium look by default", () => {
		render(<Chip>Kedai kopi</Chip>)

		const chip = screen.getByText("Kedai kopi")
		expect(chip).toHaveClass("h-[26px]", "text-[12px]", "text-text", "rounded-full", "bg-surface")
	})

	it("renders the small look", () => {
		render(<Chip size="sm">Baru</Chip>)

		expect(screen.getByText("Baru")).toHaveClass("h-6", "text-[11px]", "text-text-muted")
		expect(screen.getByText("Baru")).not.toHaveClass("h-[26px]")
	})

	it("renders the icon slot before the label", () => {
		render(<Chip icon={<svg data-testid="chip-icon" />}>Dekat kampus</Chip>)

		const chip = screen.getByText("Dekat kampus")
		expect(chip.firstElementChild).toContainElement(screen.getByTestId("chip-icon"))
	})

	it("renders no icon wrapper when no icon is given", () => {
		render(<Chip>Tanpa ikon</Chip>)

		expect(screen.getByText("Tanpa ikon").children).toHaveLength(0)
	})

	it("lets a caller class win over the default", () => {
		render(<Chip className="h-8">Besar</Chip>)

		expect(screen.getByText("Besar")).toHaveClass("h-8")
		expect(screen.getByText("Besar")).not.toHaveClass("h-[26px]")
	})
})
