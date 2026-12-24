import { QueryClientProvider } from "@tanstack/react-query"
import { act, renderHook, waitFor } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { mockCompare } from "@web/test-utils/card-fixtures.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { type ReactNode, Suspense } from "react"
import { afterEach, describe, expect, it } from "vitest"
import { assistantActions, assistantStore } from "../assistant-store.ts"
import { useGuestSave } from "../use-guest-save.ts"
import { mapOf, turnWith } from "./turn-samples.ts"

setupApiServer()
afterEach(() => act(() => assistantActions.clear()))

const CLIENT = createTestQueryClient()

function wrapper(props: { children: ReactNode }) {
	return (
		<QueryClientProvider client={CLIENT}>
			<Suspense>{props.children}</Suspense>
		</QueryClientProvider>
	)
}

describe("useGuestSave", () => {
	it("menawarkan kecamatan peringkat teratas dan mencatat pilihan", async () => {
		mockCompare()
		const id = assistantActions.begin("Bandingkan")
		const turn = { ...turnWith({ map: mapOf(null, [1, 2, 3]) }), id }
		const { result } = renderHook(() => useGuestSave(turn), { wrapper })
		await waitFor(() =>
			expect(result.current?.title).toMatch(/^Simpan \p{Lu}.+ ke daftar incaran\?$/u),
		)
		expect(result.current.text).toMatch(/^Skor \d+ untuk kedai kopi\.$/)
		act(() => result.current.skip())
		expect(assistantStore.get().turns[0]?.guestChoice).toBe("skip")
	})
})
