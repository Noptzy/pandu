import { render, screen, within } from "@testing-library/react"
import { describe, expect, it } from "vitest"
import { ART_CREDIT } from "../art-copy.ts"
import { type ArtArea, ArtPanel } from "../art-panel.tsx"

const TOP: readonly ArtArea[] = [
	{ id: 15, name: "Kiaracondong", score: 70 },
	{ id: 1, name: "Coblong", score: 54 },
]

function mount(title = "Judul panel", top = TOP) {
	render(
		<ArtPanel label="Peta contoh" title={title} text="Keterangan panel" top={top}>
			<svg role="img" aria-label="isi peta" />
		</ArtPanel>,
	)
	return screen.getByRole("complementary", { name: "Peta contoh" })
}

describe("ArtPanel", () => {
	it("memuat judul, keterangan, peta, dan sumber data", () => {
		mount()
		expect(screen.getByRole("heading", { level: 2, name: "Judul panel" })).toBeInTheDocument()
		expect(screen.getByText("Keterangan panel")).toBeInTheDocument()
		expect(screen.getByRole("img", { name: "isi peta" })).toBeInTheDocument()
		expect(screen.getByText(ART_CREDIT)).toBeInTheDocument()
	})

	it("mengurutkan kecamatan teratas dengan nomor dan skornya", () => {
		mount()
		const rows = within(screen.getByRole("list")).getAllByRole("listitem")
		expect(rows.map((row) => row.textContent)).toEqual(["1Kiaracondong70", "2Coblong54"])
	})

	it("tetap memesan tempat saat skor belum datang", () => {
		mount("Judul", [])
		expect(screen.getByRole("list")).toHaveClass("min-h-[46px]")
	})

	it("memakai panel ungu di kedua tema dan membatasi lebar judul panjang", () => {
		const panel = mount("Judul ".repeat(60))
		expect(panel).toHaveClass("plum", "bg-background")
		expect(screen.getByRole("heading", { level: 2 })).toHaveClass("max-w-[18ch]")
	})
})
