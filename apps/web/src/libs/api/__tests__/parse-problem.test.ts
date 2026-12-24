import { describe, expect, it } from "vitest"
import { readProblem, tryParseJson } from "../parse-problem.ts"

const EMPTY = { code: "UNKNOWN", requestId: null, errors: [] }

describe("tryParseJson", () => {
	it("returns the parsed value", () => {
		expect(tryParseJson('{"a":[1,2]}')).toEqual({ ok: true, value: { a: [1, 2] } })
	})

	it("treats a valid null as a successful parse", () => {
		expect(tryParseJson("null")).toEqual({ ok: true, value: null })
	})

	it.each([[""], ["   "], ["{"], ['{"a":'], ["<html></html>"], ["undefined"], ["{'a':1}"]])(
		"reports %j as not JSON",
		(text) => {
			expect(tryParseJson(text)).toEqual({ ok: false })
		},
	)
})

describe("readProblem", () => {
	it("reads code, request id and field issues from a full problem", () => {
		const problem = readProblem(
			JSON.stringify({
				type: "about:blank",
				title: "Unprocessable Entity",
				status: 422,
				detail: "Jenis usaha tidak dikenal.",
				code: "VALIDATION_FAILED",
				requestId: "req-1",
				errors: [{ location: "query.profile", code: "UNKNOWN_PROFILE", detail: "x" }],
			}),
		)
		expect(problem).toEqual({
			code: "VALIDATION_FAILED",
			requestId: "req-1",
			errors: [{ field: "profile", code: "UNKNOWN_PROFILE" }],
		})
	})

	it("never copies the server detail", () => {
		const problem = readProblem(
			JSON.stringify({
				code: "INTERNAL_ERROR",
				detail: "SQLSTATE[42S02] at C:\\src\\db.rs:42",
				errors: [{ location: "query.ids", code: "X", detail: "SELECT * FROM area" }],
			}),
		)
		expect(JSON.stringify(problem)).not.toMatch(/sql|select|db\.rs/i)
	})

	it("returns the empty problem when every optional member is missing", () => {
		expect(readProblem(JSON.stringify({ status: 500 }))).toEqual(EMPTY)
	})

	it.each([[""], ["<html>boom</html>"], ["null"], ["[]"], ['"text"'], ["42"], ["true"]])(
		"returns the empty problem for the body %j",
		(text) => {
			expect(readProblem(text)).toEqual(EMPTY)
		},
	)

	it.each([
		["RATE_LIMITED"],
		["not_found"],
		[""],
		["constructor"],
		["__proto__"],
		[404],
		[null],
		[["NOT_FOUND"]],
	])("maps the code %j to UNKNOWN", (code) => {
		expect(readProblem(JSON.stringify({ code })).code).toBe("UNKNOWN")
	})

	it.each([[42], [null], [{}], [["a"]], [true]])(
		"ignores a request id of the wrong type %j",
		(requestId) => {
			expect(readProblem(JSON.stringify({ code: "NOT_FOUND", requestId })).requestId).toBeNull()
		},
	)

	it.each([["nope"], [{}], [null], [7]])("ignores errors that are not an array %j", (errors) => {
		expect(readProblem(JSON.stringify({ code: "VALIDATION_FAILED", errors })).errors).toEqual([])
	})

	it("drops malformed entries and keeps the good ones", () => {
		const errors = [
			null,
			"text",
			7,
			[],
			{ location: "query.ids" },
			{ location: "query.ids", code: 5 },
			{ location: "query.ids", code: "AREA_COUNT" },
		]
		expect(readProblem(JSON.stringify({ errors })).errors).toEqual([
			{ field: "ids", code: "AREA_COUNT" },
		])
	})

	it.each([
		["query.ids", "ids"],
		["body.email", "email"],
		["body.address.street", "address.street"],
		["query", null],
		["", null],
		["query.", null],
	])("turns the location %j into the field %j", (location, field) => {
		const problem = readProblem(JSON.stringify({ errors: [{ location, code: "REQUIRED" }] }))
		expect(problem.errors).toEqual([{ field, code: "REQUIRED" }])
	})

	it("gives an issue without a location no field", () => {
		const problem = readProblem(JSON.stringify({ errors: [{ code: "REQUIRED" }] }))
		expect(problem.errors).toEqual([{ field: null, code: "REQUIRED" }])
	})

	it("handles thousands of issues", () => {
		const errors = Array.from({ length: 5000 }, (_, index) => ({
			location: `body.f${index}`,
			code: "REQUIRED",
		}))
		expect(readProblem(JSON.stringify({ errors })).errors).toHaveLength(5000)
	})
})
