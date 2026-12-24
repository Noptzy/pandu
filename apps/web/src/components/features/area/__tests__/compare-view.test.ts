import { buildComparison } from "@web/test-utils/card-fixtures.ts"
import { describe, expect, it } from "vitest"
import { compareHeading, splitSummary, toCompareView } from "../compare-view.ts"

const IDS = [11, 18, 20]

function build(ids: readonly number[] = IDS, profile: "kopi" | "makan" = "kopi") {
	return toCompareView(buildComparison(ids), ids, profile)
}

describe("compareHeading", () => {
	it("menyebut jumlah kecamatan dan profil usaha", () => {
		expect(compareHeading(3, "kopi")).toEqual({
			title: "Perbandingan 3 kecamatan",
			subtitle: "Untuk kedai kopi, skor dari rumus yang sama",
		})
		expect(compareHeading(2, "makan").subtitle).toContain("warung makan")
	})
})

describe("splitSummary", () => {
	it("memisahkan kalimat pemenang agar bisa ditebalkan", () => {
		expect(splitSummary("Coblong unggul dengan skor 54.", "Coblong")).toEqual({
			lead: "Coblong unggul",
			rest: " dengan skor 54.",
		})
	})

	it("menaruh semuanya di bagian biasa bila kalimat tidak diawali nama pemenang", () => {
		expect(splitSummary("Hasil seimbang.", "Coblong")).toEqual({
			lead: "",
			rest: "Hasil seimbang.",
		})
		expect(splitSummary("Hasil", "")).toEqual({ lead: "", rest: "Hasil" })
	})
})

describe("toCompareView", () => {
	it("memberi huruf menurut urutan pilihan dan menandai pemenang", () => {
		const view = build()
		expect(view.columns.map((column) => [column.letter, column.name, column.isWinner])).toEqual([
			["A", "Coblong", false],
			["B", "Lengkong", true],
			["C", "Sukajadi", false],
		])
		expect(view.winnerId).toBe(18)
	})

	it("menyusun baris skor, vonis, enam faktor, kafe, dan calon pelanggan", () => {
		const view = build()
		expect(view.rows.map((row) => row.id)).toEqual([
			"score",
			"verdict",
			"demand",
			"fit",
			"competition",
			"access",
			"attractors",
			"purchasing",
			"count",
			"customers",
		])
	})

	it("menandai nilai tertinggi tiap faktor, termasuk saat seri", () => {
		const view = build()
		const demand = view.rows.find((row) => row.id === "demand")
		expect(demand?.cells.map((cell) => cell.isBest)).toEqual([true, false, false])
		const competition = view.rows.find((row) => row.id === "competition")
		expect(competition?.cells.map((cell) => cell.isBest)).toEqual([false, false, true])
		const base = buildComparison([1, 2])
		const [first] = base.areas
		const twins = first ? [first, { ...first, id: 2 }] : []
		const tie = toCompareView({ ...base, areas: twins }, [1, 2], "kopi")
		expect(tie.rows.find((row) => row.id === "demand")?.cells.every((cell) => cell.isBest)).toBe(
			true,
		)
	})

	it("mengurutkan kolom menurut pilihan walau API mengirim urutan lain", () => {
		const comparison = buildComparison(IDS)
		const reversed = { ...comparison, areas: [...comparison.areas].reverse() }
		const view = toCompareView(reversed, IDS, "kopi")
		expect(view.columns.map((column) => column.id)).toEqual(IDS)
	})

	it("memakai baris restoran untuk warung makan", () => {
		const view = build(IDS, "makan")
		expect(view.rows.find((row) => row.id === "count")?.label).toBe("Restoran")
		expect(view.rows.find((row) => row.id === "count")?.cells[0]?.text).toBe("475")
	})

	it("memberi tanda strip pada faktor yang tidak dikirim untuk satu kecamatan", () => {
		const comparison = buildComparison([11, 18])
		const [first, second] = comparison.areas
		const cut = { ...comparison, areas: [first, { ...second, factors: second?.factors.slice(1) }] }
		const view = toCompareView(cut as typeof comparison, [11, 18], "kopi")
		const demand = view.rows.find((row) => row.id === "demand")
		expect(demand?.cells[1]).toMatchObject({ text: "-", scale: null, isBest: false })
	})

	it("menghilangkan ringkasan bila API mengirim kalimat kosong", () => {
		const comparison = { ...buildComparison(IDS), summary: "   " }
		expect(toCompareView(comparison, IDS, "kopi").summary).toBeNull()
	})

	it("tidak gagal bila daftar kecamatan kosong", () => {
		const comparison = { ...buildComparison([]), areas: [] }
		const view = toCompareView(comparison, [], "kopi")
		expect(view.columns).toEqual([])
		expect(view.rows.every((row) => row.cells.length === 0)).toBe(true)
	})

	it("menyusun kolom dengan nama dan sasaran fokus tombol keluarkan sendiri", () => {
		const view = build()
		expect(view.columns.map((column) => column.removeLabel)).toEqual([
			"Keluarkan Coblong",
			"Keluarkan Lengkong",
			"Keluarkan Sukajadi",
		])
		expect(view.columns.map((column) => column.removeTarget)).toEqual([
			"remove-11",
			"remove-18",
			"remove-20",
		])
	})

	it("menulis tanda strip, bukan nol, untuk angka yang tidak sah dan tidak menandainya terbaik", () => {
		const comparison = buildComparison([11, 18])
		const [first, second] = comparison.areas
		const broken = {
			...comparison,
			areas: [
				first,
				{
					...second,
					score: Number.NaN,
					potentialCustomers: Number.NaN,
					factors: second?.factors.map((factor, index) =>
						index === 0 ? { ...factor, value: Number.NaN } : factor,
					),
				},
			],
		}
		const view = toCompareView(broken as typeof comparison, [11, 18], "kopi")
		expect(view.rows.find((row) => row.id === "score")?.cells[1]?.text).toBe("-")
		expect(view.rows.find((row) => row.id === "customers")?.cells[1]?.text).toBe("-")
		expect(view.rows.find((row) => row.id === "demand")?.cells[1]).toMatchObject({
			text: "-",
			scale: null,
			isBest: false,
		})
	})

	it("mengenali faktor lewat key walau huruf kodenya berbeda antar kecamatan", () => {
		const comparison = buildComparison([11, 18])
		const [first, second] = comparison.areas
		const recoded = {
			...comparison,
			areas: [
				first,
				{ ...second, factors: second?.factors.map((factor) => ({ ...factor, code: "?" })) },
			],
		}
		const view = toCompareView(recoded as typeof comparison, [11, 18], "kopi")
		const demand = view.rows.find((row) => row.id === "demand")
		expect(demand?.cells.map((cell) => cell.text)).not.toContain("-")
	})
})
