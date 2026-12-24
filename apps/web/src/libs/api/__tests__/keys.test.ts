import { describe, expect, it } from "vitest"
import { queryKeys } from "../keys.ts"

function startsWith(key: readonly unknown[], prefix: readonly unknown[]) {
	return prefix.every((part, index) => Object.is(key[index], part))
}

describe("areas keys", () => {
	it("nests list, detail and compare under the areas root", () => {
		expect(queryKeys.areas.all).toEqual(["areas"])
		expect(queryKeys.areas.list("coffee")).toEqual(["areas", "list", "coffee"])
		expect(queryKeys.areas.detail(15, "eatery")).toEqual(["areas", "detail", "eatery", 15])
		expect(queryKeys.areas.compare([1, 12], "coffee")).toEqual([
			"areas",
			"compare",
			"coffee",
			[1, 12],
		])
	})

	it("lets a prefix invalidate every key of its kind", () => {
		expect(startsWith(queryKeys.areas.list("coffee"), queryKeys.areas.lists())).toBe(true)
		expect(startsWith(queryKeys.areas.detail(1, "coffee"), queryKeys.areas.details())).toBe(true)
		expect(startsWith(queryKeys.areas.list("coffee"), queryKeys.areas.all)).toBe(true)
		expect(startsWith(queryKeys.areas.list("coffee"), queryKeys.areas.details())).toBe(false)
	})

	it("separates profiles, ids and kinds", () => {
		expect(queryKeys.areas.list("coffee")).not.toEqual(queryKeys.areas.list("eatery"))
		expect(queryKeys.areas.detail(1, "coffee")).not.toEqual(queryKeys.areas.detail(2, "coffee"))
		expect(queryKeys.areas.detail(1, "coffee")).not.toEqual(queryKeys.areas.detail(1, "eatery"))
		expect(queryKeys.areas.compare([1, 12], "coffee")).not.toEqual(
			queryKeys.areas.compare([12, 1], "coffee"),
		)
	})

	it("accepts the boundary ids and an empty compare list", () => {
		expect(queryKeys.areas.detail(0, "coffee")).toEqual(["areas", "detail", "coffee", 0])
		expect(queryKeys.areas.detail(32767, "coffee")).toEqual(["areas", "detail", "coffee", 32767])
		expect(queryKeys.areas.compare([], "coffee")).toEqual(["areas", "compare", "coffee", []])
	})

	it("copies the compare ids so later mutation cannot change the key", () => {
		const ids = [1, 12]
		const key = queryKeys.areas.compare(ids, "coffee")
		ids.push(99)
		expect(key[3]).toEqual([1, 12])
	})

	it("stays JSON-serializable so the cache can hash it", () => {
		const key = queryKeys.areas.compare([3, 4, 5], "eatery")
		expect(JSON.parse(JSON.stringify(key))).toEqual(key)
	})
})

describe("map keys", () => {
	it("gives static keys for the map layers", () => {
		expect(queryKeys.map.all).toEqual(["map"])
		expect(queryKeys.map.points).toEqual(["map", "points"])
		expect(queryKeys.map.areas).toEqual(["map", "areas"])
	})

	it("keeps map keys apart from each other and from areas", () => {
		expect(queryKeys.map.points).not.toEqual(queryKeys.map.areas)
		expect(startsWith(queryKeys.map.points, queryKeys.map.all)).toBe(true)
		expect(startsWith(queryKeys.map.points, queryKeys.areas.all)).toBe(false)
	})
})

describe("owner keys", () => {
	it("keeps waiting and decided approvals apart under one root", () => {
		expect(queryKeys.approvals.list("pending")).toEqual(["approvals", "list", "pending"])
		expect(queryKeys.approvals.list("decided")).toEqual(["approvals", "list", "decided"])
		expect(startsWith(queryKeys.approvals.list("pending"), queryKeys.approvals.all)).toBe(true)
	})

	it("never lets the watchlist be invalidated by the areas or approvals prefix", () => {
		expect(queryKeys.watchlist.list).toEqual(["watchlist", "list"])
		expect(startsWith(queryKeys.watchlist.list, queryKeys.watchlist.all)).toBe(true)
		expect(startsWith(queryKeys.watchlist.list, queryKeys.areas.all)).toBe(false)
		expect(startsWith(queryKeys.watchlist.list, queryKeys.approvals.all)).toBe(false)
	})
})
