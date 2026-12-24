import { describe, expect, it } from "vitest"
import { menuPhoto } from "../menu-photo.ts"

describe("menuPhoto", () => {
	it("mengenali nama walau huruf dan spasinya berbeda", () => {
		expect(menuPhoto("  Es  KOPI susu ")).toBe("/menu/es-kopi-susu.webp")
	})

	it("tidak menebak foto untuk menu lain", () => {
		expect(menuPhoto("Es Kopi Pandan")).toBeNull()
		expect(menuPhoto("")).toBeNull()
	})
})
