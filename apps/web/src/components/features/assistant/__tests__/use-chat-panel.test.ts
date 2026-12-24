import { act, renderHook, waitFor } from "@testing-library/react"
import { setupApiServer } from "@web/test-utils/api-server.ts"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper.tsx"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { resetAssistant } from "../assistant-run.ts"
import { assistantActions } from "../assistant-store.ts"
import { useChatPanel } from "../use-chat-panel.ts"
import { answer, mockAssistant } from "./assistant-sse.ts"

setupApiServer()

beforeEach(() => {
	resetAssistant()
	assistantActions.forgetOwner()
})

function mount(forwarded?: string, onForwarded?: () => void) {
	return renderHook(() => useChatPanel({ profile: null, forwarded, onForwarded }), {
		wrapper: queryWrapper(createTestQueryClient()),
	})
}

describe("useChatPanel", () => {
	it("menjalankan pertanyaan yang diteruskan", async () => {
		const bodies = mockAssistant([answer("Siap")])
		const taken = vi.fn()
		const { result } = mount("Susun produksi besok", taken)
		await waitFor(() => expect(result.current.turns[0]?.answer?.text).toBe("Siap"))
		expect(bodies).toEqual([
			{ message: "Susun produksi besok", profile: null, conversationId: null },
		])
		expect(taken).toHaveBeenCalledTimes(1)
	})

	it("kosong sampai ada giliran", () => {
		const { result } = mount()
		expect(result.current.isEmpty).toBe(true)
		act(() => {
			assistantActions.begin("halo")
		})
		expect(result.current.isEmpty).toBe(false)
		expect(result.current.lastId).toBe(result.current.turns[0]?.id)
	})
})
