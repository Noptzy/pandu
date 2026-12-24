import { describe, expect, it } from "vitest"
import * as barrel from "../index.ts"

describe("cooldown barrel", () => {
	it("exposes the factory and the hook and nothing more", () => {
		expect(Object.keys(barrel).sort()).toEqual(["createCooldown", "useCooldown"])
	})
})
