import { describe, expect, it } from "vitest"
import * as dialkit from "../index.ts"

describe("libs/dialkit", () => {
	it("hanya mengekspor yang dipakai di luar", () => {
		expect(Object.keys(dialkit).sort()).toEqual([
			"RASA",
			"RASA_DEFAULTS",
			"defaultsOf",
			"rasaStore",
			"resetRasa",
			"setRasa",
			"useRasa",
		])
	})

	it("tidak membawa panel DialKit ke dalam ekspor", () => {
		expect(Object.keys(dialkit)).not.toContain("mountRasaDialKit")
	})
})
