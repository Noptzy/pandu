import { ApiError, NetworkError } from "@web/libs/api"
import { describe, expect, it } from "vitest"
import { describeFailure } from "../load-failure.ts"

describe("describeFailure", () => {
	it("menjelaskan koneksi terputus tanpa kode", () => {
		const failure = describeFailure(new NetworkError("network"))
		expect(failure.text).toContain("Koneksi")
		expect(failure.helpCode).toBeNull()
	})

	it("memberi kode bantuan untuk kesalahan server", () => {
		const error = new ApiError({
			status: 500,
			code: "INTERNAL_ERROR",
			requestId: "r-1",
			errors: [],
		})
		expect(describeFailure(error).helpCode).toBe("r-1")
	})

	it("tidak membocorkan pesan asli", () => {
		expect(describeFailure(new Error("SELECT gagal")).text).not.toContain("SELECT")
	})
})
