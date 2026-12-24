import { describe, expect, it } from "vitest"
import { ORB_STATES } from "../orb-types.ts"

describe("ORB_STATES", () => {
	it("lists the six face states in order", () => {
		expect(ORB_STATES).toEqual(["idle", "listening", "thinking", "streaming", "done", "error"])
	})

	it("has no duplicates", () => {
		expect(new Set(ORB_STATES).size).toBe(ORB_STATES.length)
	})
})
