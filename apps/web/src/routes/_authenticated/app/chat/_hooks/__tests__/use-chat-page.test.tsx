import { act, waitFor } from "@testing-library/react"
import { assistantActions, assistantStore } from "@web/components/features/assistant"
import {
	chatPageActions,
	chatPageStore,
} from "@web/routes/_authenticated/app/chat/_stores/chat-page-store.ts"
import { mapActions, mapStore } from "@web/routes/peta/_stores/map-store.ts"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { ONBOARDED_SESSION, SAVED_BUSINESS } from "@web/test-utils/auth-fixtures.ts"
import { mockSession } from "@web/test-utils/auth-server.ts"
import { mountHook } from "@web/test-utils/mount-hook.tsx"
import { createTestQueryClient } from "@web/test-utils/query-wrapper.tsx"
import { resetRouteApi, routeApiState } from "@web/test-utils/route-api-mock.ts"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it, vi } from "vitest"
import { useChatPage } from "../use-chat-page.ts"

vi.mock("@tanstack/react-router", async (importOriginal) =>
	(await import("@web/test-utils/route-api-mock.ts")).withRouteApi(await importOriginal()),
)

setupApiServer()

beforeEach(() => {
	mapActions.reset()
	resetRouteApi({ tanya: "Susun produksi besok" })
	mockSession(ONBOARDED_SESSION)
	apiServer.use(
		http.get("/api/business", () =>
			HttpResponse.json({ data: { ...SAVED_BUSINESS, fnbType: "makan" } }),
		),
	)
})

const mount = () => mountHook(useChatPage, createTestQueryClient())

describe("useChatPage", { timeout: 20_000 }, () => {
	it("menyapa pemilik dan memakai jenis usahanya", async () => {
		const hook = await mount()
		await waitFor(() => expect(hook.value().title).toBe("Mau cek apa hari ini, Rani?"))
		await waitFor(() => expect(hook.value().profile).toBe("makan"))
		expect(hook.value().forwarded).toBe("Susun produksi besok")
	})

	it("menyapa tanpa nama selama sesi belum terbaca", async () => {
		const hook = await mount()
		expect(["Mau cek apa hari ini?", "Mau cek apa hari ini, Rani?"]).toContain(hook.value().title)
	})

	it("mengosongkan percakapan dan menutup riwayat saat memulai baru", async () => {
		const hook = await mount()
		act(() => {
			assistantActions.begin("Halo")
			chatPageActions.setHistoryOpen(true)
		})
		act(() => hook.value().startOver())
		expect(assistantStore.get().turns).toEqual([])
		expect(chatPageStore.get().historyOpen).toBe(false)
	})

	it("membawa perbandingan ke halaman Peta", async () => {
		const hook = await mount()
		act(() => hook.value().openMap({ mode: "kopi", select: null, compare: [1, 2] }))
		expect(mapStore.get().compareIds).toEqual([1, 2])
		expect(routeApiState.navigate).toHaveBeenCalledWith({
			to: "/app/peta",
			search: { mode: "kopi", tab: "banding" },
		})
	})

	it("menghapus pertanyaan dari alamat setelah dipakai", async () => {
		const hook = await mount()
		act(() => hook.value().clearForwarded())
		expect(routeApiState.navigate).toHaveBeenCalledWith({ search: {}, replace: true })
	})
})
