import { buildSummaries, pick } from "@web/test-utils/peta-fixtures.ts"
import { describe, expect, it } from "vitest"
import { panelKind, selectionOf, toSelectionSummary } from "../side-panel-view.ts"

const summaries = buildSummaries(30, "coffee")
const first = pick(summaries, 0)

describe("panelKind", () => {
	it("menampilkan ajakan bila belum ada pilihan", () => {
		expect(panelKind("detail", 0, "none")).toBe("empty")
	})

	it("menampilkan rincian bila kecamatan terpilih dikenal", () => {
		expect(panelKind("detail", 0, "known")).toBe("detail")
	})

	it("menampilkan pesan ramah bila nomor kecamatan di alamat tidak dikenal", () => {
		expect(panelKind("detail", 0, "unknown")).toBe("missing")
	})

	it("menampilkan perbandingan hanya bila diminta dan ada dua area atau lebih", () => {
		expect(panelKind("compare", 2, "known")).toBe("compare")
		expect(panelKind("compare", 3, "none")).toBe("compare")
		expect(panelKind("compare", 3, "unknown")).toBe("compare")
		expect(panelKind("compare", 1, "known")).toBe("detail")
		expect(panelKind("compare", 0, "none")).toBe("empty")
		expect(panelKind("compare", 1, "unknown")).toBe("missing")
	})
})

describe("selectionOf", () => {
	it("membedakan tanpa pilihan, nomor dikenal, dan nomor tidak dikenal", () => {
		expect(selectionOf(null, summaries)).toBe("none")
		expect(selectionOf(0, summaries)).toBe("known")
		expect(selectionOf(29, summaries)).toBe("known")
		expect(selectionOf(30, summaries)).toBe("unknown")
		expect(selectionOf(999, summaries)).toBe("unknown")
		expect(selectionOf(-1, summaries)).toBe("unknown")
	})

	it("menganggap semua nomor tidak dikenal bila daftar kosong", () => {
		expect(selectionOf(0, [])).toBe("unknown")
		expect(selectionOf(null, [])).toBe("none")
	})
})

describe("toSelectionSummary", () => {
	it("merangkum skor untuk mode kedai kopi", () => {
		expect(toSelectionSummary(first, 30, "kopi", "kopi")).toMatchObject({
			title: "Kiaracondong",
			rankLine: "Peringkat 1 dari 30 untuk kedai kopi",
			value: "89",
			unit: "dari 100",
			verdict: "Potensial",
		})
	})

	it("menyebut warung makan saat profil makan", () => {
		expect(toSelectionSummary(first, 30, "makan", "makan").rankLine).toBe(
			"Peringkat 1 dari 30 untuk warung makan",
		)
	})

	it("merangkum kepadatan tanpa vonis pada mode sebaran", () => {
		const view = toSelectionSummary(first, 30, "sebaran", "kopi")
		expect(view.rankLine).toBe(`Terpadat ke-${first.densityRank} dari 30 kecamatan`)
		expect(view.unit).toBe("titik usaha per km²")
		expect(view.verdict).toBeNull()
	})
})
