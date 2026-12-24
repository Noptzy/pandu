import { afterEach, describe, expect, it } from "vitest"
import { forgotCooldown } from "../forgot-cooldown.ts"
import { editForgotEmail, forgotStore, markSent, resetForgot } from "../forgot-store.ts"

afterEach(resetForgot)

describe("forgotStore", () => {
	it("mulai dari isian kosong", () => {
		expect(forgotStore.get()).toEqual({ email: "", sent: false })
	})

	it("menyimpan email yang sudah dikirimi", () => {
		markSent("rani@kopisenja.id")
		expect(forgotStore.get()).toEqual({ email: "rani@kopisenja.id", sent: true })
	})

	it("mempertahankan email saat kembali ke isian", () => {
		markSent("rani@kopisenja.id")
		editForgotEmail()
		expect(forgotStore.get()).toEqual({ email: "rani@kopisenja.id", sent: false })
	})

	it("membuang email dan hitung mundur saat diulang", () => {
		markSent("rani@kopisenja.id")
		forgotCooldown.start(30)
		resetForgot()
		expect(forgotStore.get()).toEqual({ email: "", sent: false })
		expect(forgotCooldown.store.get().remaining).toBe(0)
	})
})
