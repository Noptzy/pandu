import { render } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { ScoreBar } from "../score-bar.tsx"

function setup(lead: boolean, scale = "scaleX(0.50)") {
	const { container } = render(<ScoreBar scale={scale} lead={lead} />)
	return container.firstElementChild as HTMLElement
}

describe("ScoreBar", () => {
	it("mengisi sebagian lajur sesuai skala dan disembunyikan dari pembaca layar", () => {
		const bar = setup(false)
		expect(bar).toHaveAttribute("aria-hidden", "true")
		expect((bar.firstElementChild as HTMLElement).style.transform).toBe("scaleX(0.5)")
	})

	it("memakai warna skor biasa, dan warna aksen untuk yang unggul", () => {
		expect(setup(false).firstElementChild).toHaveClass("bg-score-2")
		expect(setup(true).firstElementChild).toHaveClass("bg-accent")
		expect(setup(true)).toHaveAttribute("data-lead", "true")
	})

	it("menerima skala kosong penuh tanpa kesalahan", () => {
		expect(() => setup(false, "scaleX(0.00)")).not.toThrow()
		expect(() => setup(true, "scaleX(1.00)")).not.toThrow()
	})
})
