import { describe, expect, it } from "vitest"
import { dropDraft, peekDraft, stashDrafts, watchDraft } from "../form-drafts.ts"

describe("form drafts", () => {
	it("keeps what an open form holds, only for the same person", () => {
		const stop = watchDraft("menu:new", () => ({ name: "Es Kopi" }))

		stashDrafts("rani")
		stop()

		expect(peekDraft("rani", "menu:new")).toEqual({ name: "Es Kopi" })
		expect(peekDraft("budi", "menu:new")).toBeUndefined()
		dropDraft("rani", "menu:new")
		expect(peekDraft("rani", "menu:new")).toBeUndefined()
	})

	it("keeps nothing when nobody is known or the form already closed", () => {
		const stop = watchDraft("sale", () => ({ quantity: "3" }))
		stashDrafts(undefined)
		stop()
		stashDrafts("rani")

		expect(peekDraft("rani", "sale")).toBeUndefined()
		expect(peekDraft(undefined, "sale")).toBeUndefined()
	})

	it("is not unregistered by the clean-up of an older form with the same name", () => {
		const stopFirst = watchDraft("profile", () => "lama")
		const stopSecond = watchDraft("profile", () => "baru")

		stopFirst()
		stashDrafts("rani")
		stopSecond()

		expect(peekDraft("rani", "profile")).toBe("baru")
		dropDraft("rani", "profile")
	})
})
