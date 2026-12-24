import { afterEach, describe, expect, it } from "vitest"
import { forgotCooldown } from "../forgot-cooldown.ts"

afterEach(() => forgotCooldown.clear())

describe("forgotCooldown", () => {
	it("diam sampai dimulai, lalu menghitung dari angka server", () => {
		expect(forgotCooldown.store.get().remaining).toBe(0)
		forgotCooldown.start(45)
		expect(forgotCooldown.store.get().remaining).toBe(45)
	})

	it("membatasi angka server yang tidak masuk akal", () => {
		forgotCooldown.start(86_400)
		expect(forgotCooldown.store.get().remaining).toBe(300)
	})
})
