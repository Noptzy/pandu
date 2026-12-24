import { act, renderHook, waitFor } from "@testing-library/react"
import { apiServer, setupApiServer } from "@web/test-utils/api-server.ts"
import { mockPetaApi } from "@web/test-utils/peta-fixtures.ts"
import { createTestQueryClient, queryWrapper } from "@web/test-utils/query-wrapper.tsx"
import { HttpResponse, http } from "msw"
import { beforeEach, describe, expect, it } from "vitest"
import { landingActions } from "../landing-store.ts"
import { useHero } from "../use-hero.ts"

setupApiServer()

beforeEach(() => {
	landingActions.reset()
	mockPetaApi()
})

const mount = () => renderHook(useHero, { wrapper: queryWrapper(createTestQueryClient()) }).result

describe("useHero", () => {
	it("membuka Coblong lebih dulu lalu mengikuti pilihan", async () => {
		const result = mount()
		await waitFor(() => expect(result.current.areaId).not.toBeNull())
		await waitFor(() => expect(result.current.strip.factors.length).toBeGreaterThan(0))
		act(() => result.current.pickArea(7))
		expect(result.current.areaId).toBe(7)
	})

	it("mengganti profil skor", () => {
		const result = mount()
		act(() => result.current.setProfile("makan"))
		expect(result.current.mode).toBe("makan")
	})

	it("menyebut gagal tanpa angka palsu", async () => {
		apiServer.use(http.get("/api/areas", () => HttpResponse.json({}, { status: 403 })))
		const result = mount()
		await waitFor(() => expect(result.current.strip.name).toBe("Skor belum bisa dimuat"))
		expect(result.current.strip.score).toBe("–")
	})
})
