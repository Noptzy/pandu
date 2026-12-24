import { describe, expect, it } from "vitest"
import { fieldErrorMessage } from "../field-error.ts"

describe("fieldErrorMessage", () => {
	it("returns a plain string error", () => {
		expect(fieldErrorMessage(["Tulis emailmu dulu."])).toBe("Tulis emailmu dulu.")
	})

	it("reads the message of a schema issue", () => {
		expect(
			fieldErrorMessage([{ message: "Kata sandi minimal 12 karakter.", path: ["password"] }]),
		).toBe("Kata sandi minimal 12 karakter.")
	})

	it("takes the first usable error and skips empty ones", () => {
		expect(fieldErrorMessage([undefined, "", null, { message: "" }, { message: "A" }, "B"])).toBe(
			"A",
		)
	})

	it.each([[[]], [[undefined]], [[null, 0, false]], [[{}]], [[{ message: 5 }]], [[[]]]])(
		"returns nothing for %j",
		(errors) => {
			expect(fieldErrorMessage(errors)).toBeUndefined()
		},
	)

	it("never prints an object it cannot read", () => {
		expect(fieldErrorMessage([{ code: "X", detail: "SELECT 1" }])).toBeUndefined()
	})
})
