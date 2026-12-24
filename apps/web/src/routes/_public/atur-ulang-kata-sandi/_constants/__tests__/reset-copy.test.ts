import { describe, expect, it } from "vitest"
import { RESET_COPY, RESET_PROBLEMS } from "../reset-copy.ts"

describe("reset-copy", () => {
	it("membedakan tautan yang tidak lengkap dari yang sudah tidak berlaku", () => {
		expect(RESET_PROBLEMS.missing.title).toBe("Tautan ini belum lengkap")
		expect(RESET_PROBLEMS.rejected.title).toBe("Tautan ini sudah tidak berlaku")
		expect(RESET_PROBLEMS.missing.text).toContain("minta tautan baru")
		expect(RESET_PROBLEMS.rejected.text).toContain("30 menit")
	})

	it("menamai tombol simpan sesuai yang dikerjakan", () => {
		expect(RESET_COPY.submit).toBe("Simpan kata sandi")
	})
})
