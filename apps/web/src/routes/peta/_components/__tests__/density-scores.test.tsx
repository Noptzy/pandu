import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { DensityScores } from "../density-scores.tsx"

const CHOICES = [
	{ mode: "kopi", label: "Kedai kopi", value: "54", ariaLabel: "Kedai kopi, skor 54" },
	{ mode: "makan", label: "Warung makan", value: "-", ariaLabel: "Warung makan, skor -" },
] as const

describe("DensityScores", () => {
	it("menampilkan dua pilihan dengan nama dan skornya", () => {
		render(<DensityScores choices={CHOICES} onPick={() => undefined} />)
		expect(screen.getByRole("button", { name: "Kedai kopi, skor 54" })).toBeVisible()
		expect(screen.getByRole("button", { name: "Warung makan, skor -" })).toBeVisible()
	})

	it("mengirim mode yang dipilih, termasuk dengan papan ketik", async () => {
		const onPick = vi.fn()
		render(<DensityScores choices={CHOICES} onPick={onPick} />)
		await userEvent.click(screen.getByRole("button", { name: "Warung makan, skor -" }))
		await userEvent.tab({ shift: true })
		await userEvent.keyboard("{Enter}")
		expect(onPick.mock.calls.map((call) => call[0])).toEqual(["makan", "kopi"])
	})

	it("menerima daftar kosong", () => {
		render(<DensityScores choices={[]} onPick={() => undefined} />)
		expect(screen.queryAllByRole("button")).toHaveLength(0)
	})
})
