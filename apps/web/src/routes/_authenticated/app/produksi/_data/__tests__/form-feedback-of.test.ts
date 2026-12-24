import { ApiError, NetworkError } from "@web/libs/api"
import { describe, expect, it } from "vitest"
import { feedbackOf } from "../form-feedback-of.ts"

const rejected = (field: string | null, code: string) =>
	new ApiError({
		status: 422,
		code: "VALIDATION_FAILED",
		requestId: null,
		errors: [{ field, code }],
	})

describe("feedbackOf", () => {
	it("menempelkan kesalahan pada isiannya", () => {
		const feedback = feedbackOf(rejected("name", "NAME_TAKEN"), ["name"])
		expect(feedback.fields.name).toContain("sudah ada")
		expect(feedback.message).toBeNull()
	})

	it("menjadi pesan formulir bila isiannya tidak ada", () => {
		const feedback = feedbackOf(rejected(null, "MENU_FULL"), ["name"])
		expect(feedback.fields).toEqual({})
		expect(feedback.message).toContain("500 menu")
	})

	it("tetap memberi pesan saat jaringan putus", () => {
		expect(feedbackOf(new NetworkError("timeout"), ["name"]).message).toContain("bermasalah")
	})
})
