import { act, waitFor } from "@testing-library/react"
import {
	assistantActions,
	assistantStore,
	resetAssistant,
} from "@web/components/features/assistant"
import { clearToasts, toastStore } from "@web/components/ui/toast-store.ts"
import { conversation } from "@web/routes/_authenticated/app/chat/__tests__/chat-fixtures.ts"
import {
	chatPageActions,
	chatPageStore,
} from "@web/routes/_authenticated/app/chat/_stores/chat-page-store.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures.ts"
import { mockSession } from "@web/test-utils/auth-server.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it } from "vitest"
import { useConversations } from "../use-conversations.ts"

setupApiServer()

beforeEach(() => {
	resetAssistant()
	assistantActions.setOwner(ONBOARDED_SESSION.user.id)
	clearToasts()
	mockSession(ONBOARDED_SESSION)
	chatPageActions.setHistoryOpen(true)
	apiServer.use(
		http.get("/api/assistant/conversations", () => HttpResponse.json({ data: [conversation()] })),
		http.get("/api/assistant/conversations/:id", () => HttpResponse.json({ data: [] })),
	)
})

async function mounted() {
	const hook = await mountHook(useConversations, createTestQueryClient())
	await waitFor(() => expect(hook.value().rows).toHaveLength(1))
	return hook
}

describe("useConversations", { timeout: 20_000 }, () => {
	it("membuka percakapan, menandainya, dan menutup laci", async () => {
		const hook = await mounted()
		await waitFor(async () => {
			await act(() => hook.value().open("c1"))
			expect(assistantStore.get().conversation?.id).toBe("c1")
		})
		expect(hook.value().rows[0]?.isCurrent).toBe(true)
		expect(chatPageStore.get().historyOpen).toBe(false)
	})

	it("memberi tahu dengan bahasa biasa saat percakapan gagal dibuka", async () => {
		const hook = await mounted()
		apiServer.use(http.get("/api/assistant/conversations/:id", () => HttpResponse.error()))
		await waitFor(async () => {
			await act(() => hook.value().open("c1"))
			expect(toastStore.get().items[0]?.title).toBe("Percakapan belum bisa dibuka")
		})
	})

	it("menandai riwayat yang gagal dimuat dan bisa dicoba lagi", async () => {
		apiServer.use(
			http.get("/api/assistant/conversations", () => HttpResponse.json({}, { status: 403 })),
		)
		const hook = await mountHook(useConversations, createTestQueryClient())
		await waitFor(() => expect(hook.value().hasFailed).toBe(true))
		apiServer.use(
			http.get("/api/assistant/conversations", () => HttpResponse.json({ data: [conversation()] })),
		)
		act(() => hook.value().retry())
		await waitFor(() => expect(hook.value().rows).toHaveLength(1))
		expect(hook.value().hasFailed).toBe(false)
	})
})
