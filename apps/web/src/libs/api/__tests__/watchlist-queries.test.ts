import { QueryClient } from "@tanstack/react-query"
import { problemResponse } from "@web/test-utils/api-handlers"
import { setupApiServer } from "@web/test-utils/api-server"
import { countCalls } from "@web/test-utils/count-calls"
import { HttpResponse } from "msw"
import { describe, expect, it } from "vitest"
import { queryKeys } from "../keys.ts"
import { watchlistQueryOptions } from "../watchlist-queries.ts"

setupApiServer()

const newClient = () => new QueryClient()

describe("watchlistQueryOptions", () => {
	it("loads the list under the watchlist key, empty included", async () => {
		const calls = countCalls("/api/watchlist", () => HttpResponse.json({ data: [] }))
		const options = watchlistQueryOptions()
		expect(await newClient().fetchQuery(options)).toEqual([])
		expect(options.queryKey).toEqual(queryKeys.watchlist.list)
		expect(calls[0]?.search).toBe("")
	})

	it.each([
		["a body without a list", () => HttpResponse.json({ data: null })],
		["a page that is not JSON", () => new HttpResponse("<html>", { status: 200 })],
		["a lost session", () => problemResponse({ status: 401, code: "UNAUTHORIZED" })],
	])("rejects %s", async (_name, answer) => {
		countCalls("/api/watchlist", answer)
		await expect(newClient().fetchQuery(watchlistQueryOptions())).rejects.toThrow()
	})
})
