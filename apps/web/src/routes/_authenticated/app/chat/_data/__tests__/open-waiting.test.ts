import {
	assistantActions,
	assistantStore,
	resetAssistant,
} from "@web/components/features/assistant"
import { conversationListQueryOptions } from "@web/libs/api"
import { authKeys } from "@web/libs/auth"
import { conversation } from "@web/routes/_authenticated/app/chat/__tests__/chat-fixtures.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { ONBOARDED_SESSION } from "@web/test-utils/auth-fixtures.ts"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it } from "vitest"
import { openWaitingConversation } from "../open-waiting.ts"

setupApiServer()

beforeEach(() => {
	resetAssistant()
	assistantActions.forgetOwner()
})

function serve(waiting: boolean) {
	const opened: string[] = []
	apiServer.use(
		http.get("/api/assistant/conversations", () =>
			HttpResponse.json({ data: [conversation({ waiting })] }),
		),
		http.get("/api/assistant/conversations/:id", ({ params }) => {
			opened.push(String(params.id))
			return HttpResponse.json({ data: [] })
		}),
	)
	const queryClient = createTestQueryClient()
	queryClient.setQueryData(authKeys.session, ONBOARDED_SESSION)
	return { opened, queryClient }
}

describe("openWaitingConversation", () => {
	it("membuka percakapan terakhir yang masih menunggu izin", async () => {
		const { opened, queryClient } = serve(true)
		await openWaitingConversation(queryClient)
		expect(opened).toEqual(["c1"])
		expect(assistantStore.get().conversation?.id).toBe("c1")
	})

	it("tetap membuka percakapan bila permintaan daftar dibatalkan di tengah jalan", async () => {
		const { opened, queryClient } = serve(true)
		const opening = openWaitingConversation(queryClient)
		await queryClient.cancelQueries({ queryKey: conversationListQueryOptions().queryKey })
		await opening
		expect(opened).toEqual(["c1"])
	})

	it("membiarkan layar awal bila tidak ada yang menunggu", async () => {
		const { opened, queryClient } = serve(false)
		await openWaitingConversation(queryClient)
		expect(opened).toEqual([])
	})

	it("tidak menimpa percakapan yang sedang berjalan", async () => {
		const { opened, queryClient } = serve(true)
		assistantActions.setOwner(ONBOARDED_SESSION.user.id)
		assistantActions.begin("Halo")
		await openWaitingConversation(queryClient)
		expect(opened).toEqual([])
		expect(assistantStore.get().turns).toHaveLength(1)
	})

	it("diam saja saat server gagal atau sesi belum ada", async () => {
		const { queryClient } = serve(true)
		apiServer.use(http.get("/api/assistant/conversations", () => HttpResponse.error()))
		await expect(openWaitingConversation(queryClient)).resolves.toBeUndefined()
		await expect(openWaitingConversation(createTestQueryClient())).resolves.toBeUndefined()
		expect(assistantStore.get().turns).toEqual([])
	})
})
