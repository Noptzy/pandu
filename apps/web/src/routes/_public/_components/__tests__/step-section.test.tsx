import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { StepSection } from "../step-section.tsx"

describe("StepSection", () => {
	it("masuk dari kanan saat maju dan dari kiri saat mundur", () => {
		const { container, rerender } = render(<StepSection>isi langkah</StepSection>)
		const section = container.querySelector("section")
		expect(section).toHaveClass("starting:translate-x-4", "starting:opacity-0")
		rerender(<StepSection backward>isi langkah</StepSection>)
		expect(section).toHaveClass("starting:-translate-x-4")
		expect(section).not.toHaveClass("starting:translate-x-4")
	})

	it("tidak bergeser saat gerak dikurangi", () => {
		const { container } = render(<StepSection>isi langkah</StepSection>)
		expect(container.querySelector("section")).toHaveClass("motion-reduce:starting:translate-x-0")
	})

	it("menyembunyikan langkah yang tidak aktif dari pembaca layar", () => {
		render(
			<StepSection hidden>
				<button type="button">tombol</button>
			</StepSection>,
		)
		expect(screen.queryByRole("button", { name: "tombol" })).toBeNull()
	})
})
