import { render, screen } from "@testing-library/react"
import type { RankingRow } from "@web/routes/_authenticated/app/produksi/_data/ranking-preview.ts"
import { describe, expect, it } from "vitest"
import { RankingCard } from "../ranking-card.tsx"

const ROW: RankingRow = {
	id: "a",
	rank: 1,
	name: "Es Kopi Susu",
	score: "0,91",
	fill: 0.91,
	isLead: true,
	movement: "Naik 2",
	hasRisen: true,
}

describe("RankingCard", () => {
	it("mengurutkan menu dengan skor dan pergeserannya", () => {
		const second = {
			...ROW,
			id: "b",
			rank: 2,
			name: "Seblak",
			movement: null,
			hasRisen: false,
			isLead: false,
		}
		render(<RankingCard rows={[ROW, second]} notice={null} isLoading={false} />)
		expect(screen.getAllByRole("listitem")).toHaveLength(2)
		expect(screen.getByText("Naik 2")).toBeInTheDocument()
		expect(screen.getByText("Dibanding fokus terlaris")).toBeInTheDocument()
	})

	it("menampilkan alasan bila urutan tidak tersedia", () => {
		render(<RankingCard rows={[]} notice="Tambahkan menu dulu." isLoading={false} />)
		expect(screen.getByText("Tambahkan menu dulu.")).toBeInTheDocument()
		expect(screen.queryByRole("list")).toBeNull()
	})

	it("memberi tahu saat masih menghitung", () => {
		render(<RankingCard rows={[]} notice={null} isLoading />)
		expect(screen.getByRole("status")).toHaveTextContent("Menghitung urutan menu…")
	})
})
