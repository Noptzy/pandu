import { QueryClientProvider } from "@tanstack/react-query"
import { renderHook, waitFor } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockCompare } from "@web/test-utils/card-fixtures.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { type ReactNode, Suspense } from "react"
import { describe, expect, it } from "vitest"
import { useAreaTable } from "../use-area-table.ts"

setupApiServer()

function wrapper(props: { children: ReactNode }) {
	return (
		<QueryClientProvider client={CLIENT}>
			<Suspense>{props.children}</Suspense>
		</QueryClientProvider>
	)
}

const CLIENT = createTestQueryClient()

describe("useAreaTable", () => {
	it("mengurutkan menurut peringkat dan menandai yang teratas", async () => {
		mockCompare()
		const { result } = renderHook(() => useAreaTable([1, 2, 3], "kopi"), { wrapper })
		await waitFor(() => expect(result.current?.rows).toHaveLength(3))
		expect(result.current.rows.map((row) => row.letter)).toEqual(["A", "B", "C"])
		expect(result.current.rows.map((row) => row.isLead)).toEqual([true, false, false])
	})
})
