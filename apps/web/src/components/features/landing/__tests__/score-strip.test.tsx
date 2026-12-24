import { render, screen } from "@testing-library/react"
import { FULL_DETAIL } from "@web/test-utils/card-fixtures.ts"
import { describe, expect, it } from "vitest"
import { ScoreStrip } from "../score-strip.tsx"
import { toScoreStrip, waitingStrip } from "../score-strip-view.ts"

describe("ScoreStrip", () => {
	it("menampilkan skor, nama, dan enam faktor", () => {
		render(<ScoreStrip view={toScoreStrip(FULL_DETAIL, 30)} />)
		expect(screen.getByRole("heading", { level: 2, name: "Coblong" })).toBeVisible()
		expect(screen.getByText("54")).toBeVisible()
		expect(screen.getAllByRole("listitem")).toHaveLength(6)
	})

	it("tidak mengarang angka saat gagal", () => {
		render(<ScoreStrip view={waitingStrip(true)} />)
		expect(screen.getByRole("heading", { name: "Skor belum bisa dimuat" })).toBeVisible()
		expect(screen.queryAllByRole("listitem")).toHaveLength(0)
	})
})
