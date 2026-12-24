import { afterEach, describe, expect, it } from "vitest"
import { resetCooldown } from "../reset-cooldown.ts"

afterEach(() => resetCooldown.clear())

describe("resetCooldown", () => {
	it("menghitung dari angka server dan bisa dihapus", () => {
		resetCooldown.start(20)
		expect(resetCooldown.store.get().remaining).toBe(20)
		resetCooldown.clear()
		expect(resetCooldown.store.get().remaining).toBe(0)
	})

	it("membatasi angka server yang tidak masuk akal", () => {
		resetCooldown.start(9999)
		expect(resetCooldown.store.get().remaining).toBe(300)
	})
})
