import { describe, expect, it } from "vitest"
import { profileOf } from "../peta-view.ts"

describe("profileOf", () => {
	it("memakai mode sebagai profil untuk kopi dan makan", () => {
		expect(profileOf("kopi", "makan")).toBe("kopi")
		expect(profileOf("makan", "kopi")).toBe("makan")
	})

	it("memakai profil yang diingat saat mode kepadatan", () => {
		expect(profileOf("sebaran", "makan")).toBe("makan")
		expect(profileOf("sebaran", "kopi")).toBe("kopi")
	})
})
