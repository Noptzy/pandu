import { describe, expect, it } from "vitest"
import { BACK_TO_LOGIN } from "../auth-copy.ts"

describe("auth-copy", () => {
	it("menamai tombol kembali dengan jelas", () => {
		expect(BACK_TO_LOGIN).toBe("Kembali ke halaman masuk")
	})
})
