import { afterEach, describe, expect, it } from "vitest"
import { duplicateStore, ignoreDuplicates } from "../duplicate-store.ts"

afterEach(() => ignoreDuplicates(0))

describe("duplicateStore", () => {
	it("mengingat berapa baris ganda yang dibiarkan pemilik", () => {
		ignoreDuplicates(4)
		expect(duplicateStore.get().ignored).toBe(4)
	})
})
