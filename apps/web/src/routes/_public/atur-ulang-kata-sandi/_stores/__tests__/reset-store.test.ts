import { afterEach, describe, expect, it } from "vitest"
import { resetCooldown } from "../reset-cooldown.ts"
import {
	finishReset,
	openResetLink,
	rejectResetLink,
	resetPasswordReset,
	resetStore,
} from "../reset-store.ts"

afterEach(resetPasswordReset)

describe("resetStore", () => {
	it("mulai tanpa token", () => {
		expect(resetStore.get()).toEqual({ token: null, status: "form" })
	})

	it("membuka tautan baru dari keadaan apa pun dan menghapus hitung mundur", () => {
		rejectResetLink()
		resetCooldown.start(30)
		openResetLink("baru")
		expect(resetStore.get()).toEqual({ token: "baru", status: "form" })
		expect(resetCooldown.store.get().remaining).toBe(0)
	})

	it.each([
		["rejected", rejectResetLink],
		["done", finishReset],
	])("membuang token begitu statusnya %s", (status, act) => {
		openResetLink("abc")
		act()
		expect(resetStore.get()).toEqual({ token: null, status })
	})

	it("kembali bersih saat halaman ditinggalkan", () => {
		openResetLink("abc")
		finishReset()
		resetPasswordReset()
		expect(resetStore.get()).toEqual({ token: null, status: "form" })
	})
})
