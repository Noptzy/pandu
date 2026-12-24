import { render, screen } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { ScorePill, type ScoreRamp } from "../score-pill.tsx"

const ramps: ScoreRamp[] = [0, 1, 2, 3, 4]

describe("ScorePill", () => {
	it.each(ramps)("uses the score and ink colors of ramp %i", (ramp) => {
		render(<ScorePill ramp={ramp}>72</ScorePill>)

		const pill = screen.getByText("72")
		expect(pill).toHaveClass(`bg-score-${ramp}`, `text-score-ink-${ramp}`)
		expect(pill).toHaveAttribute("data-ramp", String(ramp))
	})

	it.each(ramps)("does not leak the colors of other ramps into ramp %i", (ramp) => {
		render(<ScorePill ramp={ramp}>50</ScorePill>)

		const pill = screen.getByText("50")
		for (const other of ramps.filter((value) => value !== ramp)) {
			expect(pill).not.toHaveClass(`bg-score-${other}`)
			expect(pill).not.toHaveClass(`text-score-ink-${other}`)
		}
	})

	it("keeps the pill size from the design", () => {
		render(<ScorePill ramp={2}>8</ScorePill>)

		expect(screen.getByText("8")).toHaveClass(
			"h-7",
			"min-w-[38px]",
			"rounded-[2px_12px_2px_12px]",
			"font-bold",
		)
	})

	it("renders a three digit score and a zero", () => {
		render(
			<>
				<ScorePill ramp={4}>100</ScorePill>
				<ScorePill ramp={0}>{0}</ScorePill>
			</>,
		)

		expect(screen.getByText("100")).toBeInTheDocument()
		expect(screen.getByText("0")).toBeInTheDocument()
	})

	it("lets a caller class win over the default", () => {
		render(
			<ScorePill ramp={1} className="min-w-12">
				61
			</ScorePill>,
		)

		expect(screen.getByText("61")).toHaveClass("min-w-12")
		expect(screen.getByText("61")).not.toHaveClass("min-w-9")
	})
})
