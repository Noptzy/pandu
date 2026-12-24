import type { AreaFactor, AreaFactorKey } from "@web/libs/api"
import { describe, expect, it } from "vitest"
import { barScale, orderFactors, toFactorViews } from "../card-factors.ts"

function factor(key: AreaFactorKey, value: number, weight = 20, contribution = 4): AreaFactor {
	return { key, code: "?", label: `Faktor ${key}`, value, weight, contribution }
}

function unknownFactor(key: string): AreaFactor {
	return { ...factor("demand", 1), key: key as AreaFactorKey }
}

describe("orderFactors", () => {
	it("mengurutkan sesuai prototipe lewat enum key, bukan huruf kode", () => {
		const keys = ["purchasing", "attractors", "access", "competition", "fit", "demand"] as const
		const shuffled = keys.map((key) => factor(key, 50))
		expect(orderFactors(shuffled).map((item) => item.key)).toEqual([
			"demand",
			"fit",
			"competition",
			"access",
			"attractors",
			"purchasing",
		])
	})

	it("tidak peduli huruf kode yang dikirim server", () => {
		const list = [
			{ ...factor("fit", 1), code: "A" },
			{ ...factor("demand", 2), code: "Z" },
		]
		expect(orderFactors(list).map((item) => item.key)).toEqual(["demand", "fit"])
	})

	it("menaruh key tak dikenal di akhir dengan urutan semula", () => {
		const list = [unknownFactor("z"), factor("demand", 2), unknownFactor("y")]
		expect(orderFactors(list).map((item) => item.key)).toEqual(["demand", "z", "y"])
	})

	it("tidak mengubah daftar asli dan menerima daftar kosong", () => {
		const list = [factor("purchasing", 1), factor("demand", 2)]
		orderFactors(list)
		expect(list.map((item) => item.key)).toEqual(["purchasing", "demand"])
		expect(orderFactors([])).toEqual([])
	})
})

describe("barScale", () => {
	it("mengubah nilai 0 sampai 100 menjadi skala", () => {
		expect(barScale(83)).toBe("scaleX(0.83)")
		expect(barScale(0)).toBe("scaleX(0.00)")
		expect(barScale(100)).toBe("scaleX(1.00)")
	})

	it("menjepit angka ekstrem dan tak sah", () => {
		expect(barScale(450)).toBe("scaleX(1.00)")
		expect(barScale(-20)).toBe("scaleX(0.00)")
		expect(barScale(Number.NaN)).toBe("scaleX(0.00)")
	})
})

describe("toFactorViews", () => {
	it("menyusun nilai dan bobot dalam bahasa sehari-hari", () => {
		const [view] = toFactorViews([factor("demand", 83, 20, 16.55)])
		expect(view).toMatchObject({
			label: "Faktor demand",
			key: "demand",
			value: "83",
			scale: "scaleX(0.83)",
			isLead: true,
			detail: "Bobot 20",
		})
	})

	it("menandai unggul hanya dari nilai 80 ke atas", () => {
		const views = toFactorViews([factor("demand", 79), factor("fit", 80)])
		expect(views.map((view) => view.isLead)).toEqual([false, true])
	})

	it("menambahkan petunjuk pada persaingan", () => {
		const [view] = toFactorViews([factor("competition", 10, 20, 2)])
		expect(view?.detail).toBe("Bobot 20, makin sedikit pesaing makin tinggi")
	})

	it("memberi petunjuk persaingan walau huruf kodenya bukan K", () => {
		const [view] = toFactorViews([{ ...factor("competition", 10), code: "X" }])
		expect(view?.detail).toContain("makin sedikit pesaing")
	})

	it("tidak memberi petunjuk persaingan pada faktor lain berhuruf K", () => {
		const [view] = toFactorViews([{ ...factor("demand", 10), code: "K" }])
		expect(view?.detail).not.toContain("pesaing")
	})

	it("menulis tanda strip untuk nilai yang tidak sah, bukan nol", () => {
		const [view] = toFactorViews([factor("demand", Number.NaN, Number.NaN, Number.NaN)])
		expect(view?.value).toBe("-")
		expect(view?.detail).toBe("Bobot -")
	})

	it("tetap aman bila API mengirim angka ekstrem", () => {
		const [view] = toFactorViews([factor("demand", 9_999_999, 1e9, -3.45)])
		expect(view?.scale).toBe("scaleX(1.00)")
		expect(view?.detail).toContain("1.000.000.000")
	})
})
