import { describe, expect, it } from "vitest"
import { API_BASE, buildUrl } from "../build-url.ts"

describe("buildUrl", () => {
	it("prefixes the API base and adds no question mark without a query", () => {
		expect(API_BASE).toBe("/api")
		expect(buildUrl("/health")).toBe("/api/health")
		expect(buildUrl("/health", {})).toBe("/api/health")
		expect(buildUrl("/health", { query: {} })).toBe("/api/health")
	})

	it("serializes the query and skips null and undefined", () => {
		const url = buildUrl("/areas", {
			query: { profile: "coffee", page: 0, flag: false, skip: undefined, none: null },
		})
		expect(url).toBe("/api/areas?profile=coffee&page=0&flag=false")
	})

	it("keeps an empty string value as an empty parameter", () => {
		expect(buildUrl("/areas/compare", { query: { ids: "", profile: "coffee" } })).toBe(
			"/api/areas/compare?ids=&profile=coffee",
		)
	})

	it("encodes hostile query values so they cannot add parameters", () => {
		const url = buildUrl("/areas", { query: { profile: "a&profile=b#x", q: "100% _wild_ ünï ☕" } })
		const search = new URL(url, "http://localhost").searchParams
		expect(search.getAll("profile")).toEqual(["a&profile=b#x"])
		expect(search.get("q")).toBe("100% _wild_ ünï ☕")
	})

	it("fills path tokens, encoding what could escape the segment", () => {
		expect(buildUrl("/areas/{id}", { path: { id: 15 } })).toBe("/api/areas/15")
		expect(buildUrl("/areas/{id}", { path: { id: "a/b?c=d#e" } })).toBe(
			"/api/areas/a%2Fb%3Fc%3Dd%23e",
		)
	})

	it("fills every occurrence of a token", () => {
		expect(buildUrl("/x/{id}/y/{id}", { path: { id: 3 } })).toBe("/api/x/3/y/3")
	})

	it("renders non-finite numbers as plain text for the server to reject", () => {
		expect(buildUrl("/areas/{id}", { path: { id: Number.NaN } })).toBe("/api/areas/NaN")
		expect(buildUrl("/areas/{id}", { path: { id: -1 } })).toBe("/api/areas/-1")
		expect(buildUrl("/areas/{id}", { path: { id: 32767 } })).toBe("/api/areas/32767")
	})

	it("leaves an empty segment when the path value is missing", () => {
		expect(buildUrl("/areas/{id}")).toBe("/api/areas/")
	})

	it("combines path and query", () => {
		expect(buildUrl("/areas/{id}", { path: { id: 0 }, query: { profile: "eatery" } })).toBe(
			"/api/areas/0?profile=eatery",
		)
	})
})
