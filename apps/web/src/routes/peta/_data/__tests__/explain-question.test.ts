import { describe, expect, it } from "vitest"
import { explainQuestion } from "../explain-question.ts"

describe("explainQuestion", () => {
	it.each([
		[["Coblong"], "Jelaskan perbandingan Coblong untuk kedai kopi"],
		[["Coblong", "Regol"], "Jelaskan perbandingan Coblong dan Regol untuk kedai kopi"],
		[
			["Coblong", "Regol", "Andir"],
			"Jelaskan perbandingan Coblong, Regol, dan Andir untuk kedai kopi",
		],
	])("merangkai nama %j", (names, expected) => {
		expect(explainQuestion(names, "kedai kopi")).toBe(expected)
	})
})
