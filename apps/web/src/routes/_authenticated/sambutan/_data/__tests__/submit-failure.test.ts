import { ApiError, NETWORK_REASON, NetworkError } from "@web/libs/api"
import { describe, expect, it } from "vitest"
import { incompleteFailure, submitFailure } from "../submit-failure.ts"

function problem(
	status: number,
	errors: { field: string | null; code: string }[] = [],
	retryAfter?: number,
) {
	return new ApiError({ status, code: "VALIDATION_FAILED", requestId: null, errors, retryAfter })
}

describe("submitFailure", () => {
	it("sends a stage error back to the first step", () => {
		const failure = submitFailure(problem(422, [{ field: "stage", code: "STAGE_UNKNOWN" }]))
		expect(failure).toEqual({ errors: { stage: "Pilih tahap usahamu." }, step: 0, notice: null })
	})

	it("goes back to the earliest step among several field errors", () => {
		const failure = submitFailure(
			problem(422, [
				{ field: "priceRange", code: "PRICE_RANGE_UNKNOWN" },
				{ field: "fnbType", code: "FNB_TYPE_UNKNOWN" },
			]),
		)
		expect(failure.step).toBe(1)
		expect(Object.keys(failure.errors).sort()).toEqual(["fnbType", "priceRange"])
	})

	it("maps the district and customer errors to their steps", () => {
		expect(submitFailure(problem(422, [{ field: "areaId", code: "AREA_REQUIRED" }])).step).toBe(0)
		expect(
			submitFailure(problem(422, [{ field: "customers", code: "CUSTOMER_UNKNOWN" }])).step,
		).toBe(2)
	})

	it("shows the message of a field it cannot place as a notice", () => {
		const failure = submitFailure(problem(422, [{ field: "name", code: "NAME_TOO_SHORT" }]))
		expect(failure).toEqual({ errors: {}, step: null, notice: "Nama minimal 2 huruf." })
	})

	it("uses a generic message for an unknown code", () => {
		const failure = submitFailure(problem(422, [{ field: "stage", code: "SOMETHING_NEW" }]))
		expect(failure.errors.stage).toBe("Isian ini belum benar. Periksa lagi.")
	})

	it("tells how long to wait after a rate limit", () => {
		expect(submitFailure(problem(429, [], 90)).notice).toBe(
			"Terlalu sering mencoba. Coba lagi dalam 2 menit.",
		)
	})

	it("hides everything about a server error", () => {
		const notice = submitFailure(problem(500)).notice
		expect(notice).toBe("Layanan sedang bermasalah, coba lagi sebentar.")
	})

	it("treats a dropped connection and a plain exception as a service problem", () => {
		const message = "Layanan sedang bermasalah, coba lagi sebentar."
		expect(submitFailure(new NetworkError(NETWORK_REASON.network)).notice).toBe(message)
		expect(submitFailure(new Error("boom: stack at x.rs")).notice).toBe(message)
		expect(submitFailure("string").notice).toBe(message)
	})
})

describe("incompleteFailure", () => {
	it("blames a missing name on the session", () => {
		expect(incompleteFailure("name")).toEqual({
			errors: {},
			step: null,
			notice: "Nama usahamu belum termuat. Muat ulang halaman lalu coba lagi.",
		})
	})

	it("returns to the step of an answer that is incomplete", () => {
		expect(incompleteFailure("fnbType")).toMatchObject({ step: 1 })
		expect(incompleteFailure("areaId")).toMatchObject({ step: 0 })
	})
})
