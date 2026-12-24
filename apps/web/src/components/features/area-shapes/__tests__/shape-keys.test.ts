import { describe, expect, it } from "vitest"
import { neighborShape } from "../shape-keys.ts"

const IDS = [4, 8, 15]

describe("neighborShape", () => {
	it.each([
		["ArrowRight", 4, 8],
		["ArrowDown", 8, 15],
		["ArrowLeft", 8, 4],
		["ArrowUp", 15, 8],
	])("%s dari %i menuju %i", (key, from, to) => {
		expect(neighborShape(IDS, from, key)).toBe(to)
	})

	it("berputar di kedua ujung", () => {
		expect(neighborShape(IDS, 15, "ArrowRight")).toBe(4)
		expect(neighborShape(IDS, 4, "ArrowLeft")).toBe(15)
	})

	it("mengabaikan tombol lain dan daftar kosong", () => {
		expect(neighborShape(IDS, 4, "Tab")).toBeUndefined()
		expect(neighborShape([], 4, "ArrowRight")).toBeUndefined()
	})
})
