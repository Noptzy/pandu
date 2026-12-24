import { QueryClient } from "@tanstack/react-query"
import { problemResponse } from "@web/test-utils/api-handlers"
import { setupApiServer } from "@web/test-utils/api-server"
import { countCalls } from "@web/test-utils/count-calls"
import { HttpResponse } from "msw"
import { describe, expect, it } from "vitest"
import { approvalListQueryOptions } from "../approval-queries.ts"
import { queryKeys } from "../keys.ts"

setupApiServer()

const newClient = () => new QueryClient()

describe("approvalListQueryOptions", () => {
	it.each(["pending", "decided"] as const)("asks only for %s approvals", async (status) => {
		const calls = countCalls("/api/approvals", () => HttpResponse.json({ data: [] }))
		const options = approvalListQueryOptions(status)
		expect(await newClient().fetchQuery(options)).toEqual([])
		expect(options.queryKey).toEqual(queryKeys.approvals.list(status))
		expect(calls[0]?.searchParams.get("status")).toBe(status)
	})

	it.each([
		["a body without a list", () => HttpResponse.json({ data: { total: 3 } })],
		["an empty answer", () => HttpResponse.json({})],
		["a page that is not JSON", () => new HttpResponse("<html>", { status: 200 })],
		["a refusal", () => problemResponse({ status: 403, code: "FORBIDDEN" })],
	])("rejects %s instead of reporting a number", async (_name, answer) => {
		countCalls("/api/approvals", answer)
		await expect(newClient().fetchQuery(approvalListQueryOptions("pending"))).rejects.toThrow()
	})

	it("does not ask again after a client error", async () => {
		const calls = countCalls("/api/approvals", () =>
			problemResponse({ status: 400, code: "BAD_REQUEST" }),
		)
		await expect(newClient().fetchQuery(approvalListQueryOptions("pending"))).rejects.toThrow()
		expect(calls).toHaveLength(1)
	})
})
