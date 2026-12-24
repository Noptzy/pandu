import { describe, expect, it } from "vitest"
import { NAV_ITEMS, SETTINGS_ITEM } from "../nav-items.ts"

describe("NAV_ITEMS", () => {
	it("lists the four pages of the top menu in order", () => {
		expect(NAV_ITEMS.map((item) => item.label)).toEqual(["Chat", "Ringkasan", "Peta", "Produksi"])
	})

	it("points every item under /app", () => {
		for (const item of [...NAV_ITEMS, SETTINGS_ITEM]) {
			expect(item.to).toBe(`/app/${item.key}`)
		}
	})

	it("uses unique keys, settings included", () => {
		const keys = [...NAV_ITEMS, SETTINGS_ITEM].map((item) => item.key)
		expect(new Set(keys).size).toBe(keys.length)
	})

	it("lets only Chat show the approval count", () => {
		expect(NAV_ITEMS.filter((item) => item.showsApprovals).map((item) => item.key)).toEqual([
			"chat",
		])
		expect(SETTINGS_ITEM.showsApprovals).toBeUndefined()
	})

	it("keeps Pengaturan out of the top menu", () => {
		expect(NAV_ITEMS.map((item) => item.key)).not.toContain(SETTINGS_ITEM.key)
		expect(SETTINGS_ITEM.label).toBe("Pengaturan")
	})
})
