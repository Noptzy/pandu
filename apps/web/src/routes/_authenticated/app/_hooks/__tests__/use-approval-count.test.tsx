import { QueryClient } from "@tanstack/react-query"
import { screen, waitFor } from "@testing-library/react"
import { type Approval, queryKeys } from "@web/libs/api"
import { problemResponse } from "@web/test-utils/api-handlers"
import { setupApiServer } from "@web/test-utils/api-server"
import { countCalls } from "@web/test-utils/count-calls"
import { renderInRouter } from "@web/test-utils/render-app"
import { HttpResponse } from "msw"
import { describe, expect, it } from "vitest"
import { useApprovalCount } from "../use-approval-count.ts"

setupApiServer()

function Count() {
	return <p>{`jumlah ${useApprovalCount()}`}</p>
}

function waiting(count: number): Approval[] {
	return Array.from({ length: count }, (_, index) => ({
		id: `a-${index}`,
		kind: "save_watchlist",
		status: "pending",
		title: "Simpan ke incaran",
		description: "Menunggu keputusanmu.",
		details: [],
		requestedAt: "2026-12-22T01:00:00Z",
		decidedAt: null,
		decidedByName: null,
	}))
}

describe("useApprovalCount", () => {
	it.each([0, 1, 100])("counts %i approvals that are still waiting", async (count) => {
		const calls = countCalls("/api/approvals", () => HttpResponse.json({ data: waiting(count) }))
		renderInRouter(<Count />)
		await waitFor(() => expect(calls).toHaveLength(1))
		expect(await screen.findByText(`jumlah ${count}`)).toBeInTheDocument()
		expect(calls[0]?.searchParams.get("status")).toBe("pending")
	})

	it.each([
		["the request is refused", () => problemResponse({ status: 403, code: "FORBIDDEN" })],
		["the answer is not a list", () => HttpResponse.json({ data: { total: 7 } })],
	])("shows no number when %s", async (_name, answer) => {
		const calls = countCalls("/api/approvals", answer)
		const queryClient = new QueryClient()
		renderInRouter(<Count />, queryClient)
		await waitFor(() =>
			expect(queryClient.getQueryState(queryKeys.approvals.list("pending"))?.status).toBe("error"),
		)
		expect(screen.getByText("jumlah 0")).toBeInTheDocument()
		expect(calls).toHaveLength(1)
	})
})
