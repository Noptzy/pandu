import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import type { Turn } from "../assistant-turns.ts"
import { WorkLine } from "../work-line.tsx"
import { toWorkView } from "../work-view.ts"
import { answered, stepsOf, turnWith } from "./turn-samples.ts"

function show(turn: Turn) {
	const work = toWorkView(turn)
	if (!work) throw new Error("langkah kerja kosong")
	const onToggle = vi.fn()
	render(<WorkLine work={work} onToggle={onToggle} />)
	return onToggle
}

describe("WorkLine", () => {
	it("menyembunyikan langkah sampai diminta", async () => {
		const onToggle = show(answered({ steps: stepsOf("Menghitung skor", "Membandingkan") }))
		expect(screen.queryByRole("list")).toBeNull()
		const button = screen.getByRole("button")
		expect(button).toHaveAttribute("aria-expanded", "false")
		await userEvent.click(button)
		expect(onToggle).toHaveBeenCalledOnce()
	})

	it("menampilkan tiap langkah saat dibuka", () => {
		show(answered({ steps: stepsOf("Menghitung skor", "Membandingkan"), stepsOpen: true }))
		expect(screen.getAllByRole("listitem")).toHaveLength(2)
	})

	it("mengumumkan pekerjaan yang masih berjalan", () => {
		show(turnWith({ steps: stepsOf("Menghitung skor") }))
		expect(screen.getByRole("status")).toBeInTheDocument()
	})
})
