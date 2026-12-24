import { describe, expect, it } from "vitest"
import { validateRedirectSearch } from "../redirect-search.ts"

describe("validateRedirectSearch", () => {
	it("keeps a safe internal redirect", () => {
		expect(validateRedirectSearch({ redirect: "/app/peta?kecamatan=15" })).toEqual({
			redirect: "/app/peta?kecamatan=15",
		})
	})

	it.each([
		"//evil.com",
		"https://evil.com",
		"javascript:alert(1)",
		"/\\evil.com",
		"/masuk",
		"/daftar",
		"",
		"app/beranda",
		42,
		null,
		undefined,
		["/app/chat"],
		{ toString: () => "/app/chat" },
	])("drops the unsafe or malformed value %s", (redirect) => {
		expect(validateRedirectSearch({ redirect })).toEqual({})
	})

	it("returns an empty search when there is no redirect", () => {
		expect(validateRedirectSearch({})).toEqual({})
	})

	it("drops every other search key so a link cannot smuggle state in", () => {
		expect(validateRedirectSearch({ redirect: "/app/chat", admin: "1", __proto__: "x" })).toEqual({
			redirect: "/app/chat",
		})
	})
})
