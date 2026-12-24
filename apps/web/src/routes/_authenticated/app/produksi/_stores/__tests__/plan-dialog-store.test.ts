import { afterEach, describe, expect, it } from "vitest"
import { planDialogStore, setPlanDialog } from "../plan-dialog-store.ts"

afterEach(() => setPlanDialog(false))

describe("planDialogStore", () => {
	it("mulai tertutup lalu mengikuti perintah", () => {
		expect(planDialogStore.get().isOpen).toBe(false)
		setPlanDialog(true)
		expect(planDialogStore.get().isOpen).toBe(true)
	})
})
