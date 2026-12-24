import { describe, expect, it } from "vitest"
import * as orb from "../index.ts"

describe("orb barrel", () => {
	it("exposes the component, the hook and the state list", () => {
		expect(typeof orb.OrbFace).toBe("function")
		expect(typeof orb.useOrb).toBe("function")
		expect(orb.ORB_STATES).toContain("thinking")
	})
})
