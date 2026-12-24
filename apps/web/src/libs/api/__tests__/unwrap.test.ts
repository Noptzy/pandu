import { describe, expect, it } from "vitest"
import { ApiError, NETWORK_REASON, NetworkError } from "../errors.ts"
import type { ApiResult } from "../request-types.ts"
import { unwrap, unwrapBody, unwrapList, unwrapPage } from "../unwrap.ts"

const API_FAILURE = new ApiError({ status: 404, code: "NOT_FOUND", requestId: "r1", errors: [] })
const NETWORK_FAILURE = new NetworkError(NETWORK_REASON.network)

const UNWRAPPERS: [string, (result: ApiResult<never>) => unknown][] = [
	["unwrap", unwrap],
	["unwrapList", unwrapList],
	["unwrapBody", unwrapBody],
	["unwrapPage", unwrapPage],
]

function fromJson(json: string) {
	return { data: JSON.parse(json) }
}

function thrownBy(run: () => unknown): unknown {
	try {
		run()
	} catch (thrown) {
		return thrown
	}
	return undefined
}

describe("failures", () => {
	it.each(UNWRAPPERS)("%s throws the very same ApiError", (_name, unwrapper) => {
		expect(thrownBy(() => unwrapper({ error: API_FAILURE }))).toBe(API_FAILURE)
	})

	it.each(UNWRAPPERS)("%s throws the very same NetworkError", (_name, unwrapper) => {
		expect(thrownBy(() => unwrapper({ error: NETWORK_FAILURE }))).toBe(NETWORK_FAILURE)
	})
})

describe("unwrap", () => {
	it("returns the data member of the envelope", () => {
		expect(unwrap({ data: { data: { id: 15 } } })).toEqual({ id: 15 })
	})

	it("keeps falsy but real values", () => {
		expect(unwrap({ data: { data: 0 } })).toBe(0)
		expect(unwrap({ data: { data: "" } })).toBe("")
		expect(unwrap({ data: { data: false } })).toBe(false)
	})

	it.each([["{}"], ["null"], ["[]"], ['"text"'], ["7"], ['{"data":null}'], ['{"item":{}}']])(
		"rejects the malformed body %s as an ApiError",
		(json) => {
			const thrown = thrownBy(() => unwrap(fromJson(json)))
			expect(thrown).toBeInstanceOf(ApiError)
			expect(thrown).toMatchObject({ status: 200, code: "UNKNOWN", errors: [] })
		},
	)
})

describe("unwrapList", () => {
	it("returns the array", () => {
		expect(unwrapList({ data: { data: [1, 2, 3] } })).toEqual([1, 2, 3])
	})

	it("returns an empty list as is, since empty is not an error", () => {
		expect(unwrapList({ data: { data: [] } })).toEqual([])
	})

	it("handles a thousand rows without copying them away", () => {
		const rows = Array.from({ length: 1000 }, (_, index) => ({ id: index }))
		expect(unwrapList({ data: { data: rows } })).toHaveLength(1000)
	})

	it.each([["{}"], ["null"], ["[]"], ['{"data":null}'], ['{"data":{}}'], ['{"data":"x"}']])(
		"rejects the malformed body %s",
		(json) => {
			expect(() => unwrapList(fromJson(json))).toThrow(ApiError)
		},
	)
})

describe("unwrapBody", () => {
	it("returns a raw GeoJSON body untouched", () => {
		const body = { type: "FeatureCollection", features: [] }
		expect(unwrapBody({ data: body })).toBe(body)
	})

	it.each([["null"], ["[]"], ['"text"'], ["0"], ["false"]])(
		"rejects the non-object body %s",
		(json) => {
			expect(() => unwrapBody(fromJson(json))).toThrow(ApiError)
		},
	)
})

describe("unwrapPage", () => {
	it("returns the rows together with the page numbers", () => {
		const body = { data: [1], meta: { totalItems: 1 } }
		expect(unwrapPage({ data: body })).toBe(body)
	})

	it("keeps an empty page that still has numbers", () => {
		expect(unwrapPage({ data: { data: [], meta: { totalItems: 0 } } }).data).toEqual([])
	})

	it.each([["null"], ['{"data":[]}'], ['{"meta":{}}'], ['{"data":{},"meta":{}}'], ["[]"]])(
		"rejects the malformed page %s",
		(json) => {
			expect(() => unwrapPage(fromJson(json))).toThrow(ApiError)
		},
	)
})
