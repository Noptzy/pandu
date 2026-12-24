import { describe, expect, it } from "vitest"
import { SKELETON_ROW_IDS } from "../skeleton.ts"

describe("SKELETON_ROW_IDS", () => {
	it("menyediakan sembilan kunci unik untuk baris rangka", () => {
		expect(SKELETON_ROW_IDS).toHaveLength(9)
		expect(new Set(SKELETON_ROW_IDS).size).toBe(9)
	})
})
