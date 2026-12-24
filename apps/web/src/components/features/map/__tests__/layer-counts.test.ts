import { MAP_POINTS } from "@web/test-utils/api-fixtures.ts"
import { buildMapPoints } from "@web/test-utils/peta-fixtures.ts"
import { describe, expect, it } from "vitest"
import { countLayerPoints, toLayerGroups } from "../layer-counts.ts"

const ALL_ON = {
	kafe: true,
	resto: true,
	kudapan: true,
	kampus: true,
	kantor: true,
	mal: true,
	sekolah: true,
}

describe("countLayerPoints", () => {
	it("menghitung titik per jenis", () => {
		expect(countLayerPoints(buildMapPoints())).toEqual({
			kafe: 1,
			resto: 1,
			kudapan: 0,
			kampus: 1,
			kantor: 0,
			mal: 0,
			sekolah: 0,
		})
		expect(countLayerPoints(MAP_POINTS)).toMatchObject({ resto: 1, sekolah: 1, kafe: 0 })
	})

	it("memberi nol untuk semua jenis bila tidak ada titik", () => {
		const counts = countLayerPoints({ type: "FeatureCollection", features: [] })
		expect(Object.values(counts).every((count) => count === 0)).toBe(true)
	})

	it("menghitung ribuan titik tanpa kehilangan satu pun", () => {
		const base = buildMapPoints().features[0]
		const features = Array.from({ length: 5000 }, () => base).filter((item) => item !== undefined)
		expect(countLayerPoints({ type: "FeatureCollection", features }).kafe).toBe(5000)
	})
})

describe("toLayerGroups", () => {
	it("membentuk dua kelompok dengan jumlah berpemisah ribuan dan status centang", () => {
		const counts = { ...countLayerPoints(buildMapPoints()), kafe: 1730 }
		const groups = toLayerGroups({ ...ALL_ON, mal: false }, counts)
		expect(groups.map((group) => group.id)).toEqual(["fnb", "pullers"])
		expect(groups[0]?.rows[0]).toMatchObject({ key: "kafe", count: "1.730", selected: true })
		expect(groups[1]?.rows.find((row) => row.key === "mal")).toMatchObject({ selected: false })
		expect(groups.flatMap((group) => group.rows)).toHaveLength(7)
	})
})
