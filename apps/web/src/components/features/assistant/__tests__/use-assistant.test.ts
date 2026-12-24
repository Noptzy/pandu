import { act, renderHook, waitFor } from "@testing-library/react"
import { queryKeys } from "@web/libs/api"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper.tsx"
import { delay, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { MESSAGE_MAX_LENGTH } from "../assistant-copy.ts"
import { resetAssistant } from "../assistant-run.ts"
import { assistantActions } from "../assistant-store.ts"
import { cleanQuestion, useAssistant } from "../use-assistant.ts"
import { APPROVAL_DATA, answer, frame, mockAssistant } from "./assistant-sse.ts"

setupApiServer()

beforeEach(() => {
	resetAssistant()
	assistantActions.forgetOwner()
})

function mount() {
	const client = createTestQueryClient()
	const invalidate = vi.spyOn(client, "invalidateQueries")
	const hook = renderHook(() => useAssistant("kopi"), { wrapper: queryWrapper(client) })
	return { ...hook, invalidate }
}

describe("cleanQuestion", () => {
	it("memangkas spasi dan memotong sesuai batas server", () => {
		expect(cleanQuestion("  halo  ")).toBe("halo")
		expect(cleanQuestion("a".repeat(900))).toHaveLength(MESSAGE_MAX_LENGTH)
		expect(cleanQuestion("   \n ")).toBe("")
	})
})

describe("useAssistant", () => {
	it("menolak pertanyaan kosong tanpa memanggil server", () => {
		const bodies = mockAssistant([answer("x")])
		const { result } = mount()
		act(() => {
			expect(result.current.send("   ")).toBe(false)
		})
		expect(result.current.turns).toHaveLength(0)
		expect(bodies).toHaveLength(0)
	})

	it("menyegarkan daftar persetujuan saat asisten meminta izin", async () => {
		mockAssistant([frame("approval", APPROVAL_DATA), answer("Menunggu")])
		const { result, invalidate } = mount()
		act(() => {
			result.current.send("simpan")
		})
		await waitFor(() => expect(result.current.busy).toBe(false))
		expect(invalidate).toHaveBeenCalledWith({ queryKey: queryKeys.approvals.all })
	})

	it("tidak mengirim dua kali selagi sibuk, tetapi ask mengganti giliran", async () => {
		apiServer.use(http.post("/api/assistant/messages", () => delay("infinite")))
		const { result, unmount } = mount()
		act(() => {
			result.current.send("satu")
		})
		act(() => {
			expect(result.current.send("dua")).toBe(false)
		})
		act(() => {
			expect(result.current.ask("tiga")).toBe(true)
		})
		expect(result.current.turns.map((turn) => turn.question)).toEqual(["satu", "tiga"])
		act(() => resetAssistant())
		unmount()
	})
})
