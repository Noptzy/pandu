import { render, screen } from "@testing-library/react"
import userEvent from "@testing-library/user-event"
import { describe, expect, it, vi } from "vitest"
import { CardProblem } from "../card-problem.tsx"
import type { CardProblemView } from "../problem-view.ts"

const BASE: CardProblemView = {
	title: "Rincian belum bisa dimuat",
	message: "Layanan sedang bermasalah, coba lagi sebentar.",
	retryLabel: "Coba lagi",
	onRetry: null,
	resetLabel: "",
	onReset: null,
}

function setup(extra: Partial<CardProblemView> = {}) {
	const onRetry = vi.fn()
	render(<CardProblem problem={{ ...BASE, onRetry, ...extra }} />)
	return onRetry
}

describe("CardProblem", () => {
	it("mengumumkan masalah dengan judul dan pesan, lalu memanggil coba lagi", async () => {
		const onRetry = setup()
		const alert = screen.getByRole("alert")
		expect(alert).toHaveTextContent("Rincian belum bisa dimuat")
		expect(alert).toHaveTextContent("Layanan sedang bermasalah, coba lagi sebentar.")
		await userEvent.click(screen.getByRole("button", { name: "Coba lagi" }))
		expect(onRetry).toHaveBeenCalledTimes(1)
	})

	it("menyembunyikan tombol coba lagi bila tidak ada gunanya", () => {
		setup({ onRetry: null })
		expect(screen.queryByRole("button")).toBeNull()
	})

	it("menyembunyikan tombol kedua bila tidak ada aksinya", () => {
		setup({ resetLabel: "Kosongkan pilihan", onReset: null })
		expect(screen.queryByRole("button", { name: "Kosongkan pilihan" })).toBeNull()
	})

	it("menawarkan tombol kedua bila diminta", async () => {
		const onReset = vi.fn()
		setup({ resetLabel: "Kosongkan pilihan", onReset })
		await userEvent.click(screen.getByRole("button", { name: "Kosongkan pilihan" }))
		expect(onReset).toHaveBeenCalledTimes(1)
	})

	it("membungkus pesan yang sangat panjang", () => {
		setup({ message: "x".repeat(400) })
		expect(screen.getByText("x".repeat(400)).parentElement).toHaveClass("[overflow-wrap:anywhere]")
	})
})
