import { describe, expect, it } from "vitest"
import { PROFILE_COPY } from "../profile-copy.ts"

describe("profile copy", () => {
	it("names the coffee profile and its competitors", () => {
		expect(PROFILE_COPY.coffee).toEqual({
			name: "kedai kopi",
			title: "Kedai kopi",
			competitor: "kafe",
		})
	})

	it("names the eatery profile and its competitors", () => {
		expect(PROFILE_COPY.eatery).toEqual({
			name: "warung makan",
			title: "Warung makan",
			competitor: "restoran dan warung makan",
		})
	})
})
