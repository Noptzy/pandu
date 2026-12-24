import { afterEach, describe, expect, it } from "vitest"
import { chatPageActions, chatPageStore, selectHistoryOpen } from "../chat-page-store.ts"

afterEach(() => chatPageActions.setHistoryOpen(false))

describe("chatPageStore", () => {
	it("mulai tertutup lalu mengikuti perintah", () => {
		expect(selectHistoryOpen(chatPageStore.get())).toBe(false)
		chatPageActions.setHistoryOpen(true)
		expect(selectHistoryOpen(chatPageStore.get())).toBe(true)
	})
})
