import { describe, expect, it } from "vitest"
import { EMPTY_SHAPES, toAreaShapes } from "../shape-model.ts"
import { TWO_AREAS } from "./shape-fixtures.ts"

describe("toAreaShapes", () => {
	it("mengubah tiap wilayah menjadi satu jalur tertutup", () => {
		const { shapes } = toAreaShapes(TWO_AREAS)
		expect(shapes.map((shape) => shape.name)).toEqual(["Kiaracondong", "Coblong"])
		expect(shapes[0]?.path).toMatch(/^M[\d.]+ [\d.]+L.*Z$/)
		expect(shapes[1]?.path.match(/M/g)).toHaveLength(2)
	})

	it("menaruh barat di kiri dan titik tengah di dalam kotaknya", () => {
		const [west, east] = toAreaShapes(TWO_AREAS).shapes
		expect(west?.x).toBeCloseTo(125, 0)
		expect(east?.x).toBeGreaterThan(west?.x ?? 0)
	})

	it("menyertakan ruang pinggir di viewBox", () => {
		expect(toAreaShapes(TWO_AREAS).viewBox).toMatch(/^-12 -12 1024 \d+$/)
	})

	it("tetap memesan tempat saat belum ada wilayah", () => {
		expect(toAreaShapes({ type: "FeatureCollection", features: [] })).toBe(EMPTY_SHAPES)
	})
})
